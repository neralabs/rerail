//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_lit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf585815b7a9035e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: &mut R<1>, x7: &mut R<1>) -> R<1> {
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 15];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x8 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x8, live);
	x9 = i35bdedd5006cfd63(l, lid0, live, x8, x5);
	let t6 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
	let t7 = splat(25u32);
	let t8: R<1> = R([vceqq_u32(x9[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10 = ix_on(t9, t0);
		let t11 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t10, 288);
		let t12 = iaeb9c22dc086bd16(l, lid0, t9, x0b, x0i, x1b, x1i, x2, x3, x4, t11, x5, &mut (*x7));
		res = R([vbslq_u32(t9[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t13 = splat(26u32);
		let t14: R<1> = R([vceqq_u32(x9[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		if any(&t15) {
			let t16: R<1>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t20 = [0u32; 16];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 33u32);
					t20[j] = vgetq_lane_u32::<0>(t22[0]);
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t16 = i407712e04a9c783a(l, lid0, t15, x8, x5, 33u32);
			}
			x10 = t16;
			let t23: R<1> = R([vceqq_u32(x10[0], t6[0])]);
			let t24: R<1> = R([vandq_u32(t15[0], t23[0])]);
			if any(&t24) {
				let mut t25 = t24;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], x5[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
					let t26 = splat(9u32);
					res = R([vbslq_u32(t25[0], t26[0], res[0])]);
					live = R([vbicq_u32(live[0], t25[0])]);
					t25 = R([vandq_u32(t25[0], live[0])]);
					if any(&t25) {
						let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t25 = R([vandq_u32(t25[0], t27[0])]);
					}
					if !any(&t25) { break; }
				}
			}
			let t28: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t28) {
				let t29: R<1>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
					let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
					let mut t33 = [0u32; 16];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = vgetq_lane_u32::<0>(t35[0]);
					}
					t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
				} else {
					t29 = i35bdedd5006cfd63(l, lid0, t28, x8, x10);
				}
				let t36: R<1> = R([vcneq_u32(t29[0], t7[0])]);
				let t37: R<1> = R([vandq_u32(t28[0], t36[0])]);
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], x10[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
						let t39 = splat(10u32);
						res = R([vbslq_u32(t38[0], t39[0], res[0])]);
						live = R([vbicq_u32(live[0], t38[0])]);
						t38 = R([vandq_u32(t38[0], live[0])]);
						if any(&t38) {
							let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t38 = R([vandq_u32(t38[0], t40[0])]);
						}
						if !any(&t38) { break; }
					}
				}
				let t41: R<1> = R([vandq_u32(t28[0], live[0])]);
				if any(&t41) {
					let t42 = ix_on(t41, t0);
					let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 288);
					let t44 = iaeb9c22dc086bd16(l, lid0, t41, x0b, x0i, x1b, x1i, x2, x3, x4, t43, x10, &mut (*x7));
					res = R([vbslq_u32(t41[0], t44[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t45 = splat(27u32);
			let t46: R<1> = R([vcneq_u32(x9[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let mut t48 = t47;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t48[0], x5[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
					let t49 = splat(13u32);
					res = R([vbslq_u32(t48[0], t49[0], res[0])]);
					live = R([vbicq_u32(live[0], t48[0])]);
					t48 = R([vandq_u32(t48[0], live[0])]);
					if any(&t48) {
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t48 = R([vandq_u32(t48[0], t50[0])]);
					}
					if !any(&t48) { break; }
				}
			}
			if any(&live) {
				let t51: R<1>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t55 = [0u32; 16];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], 35u32);
						t55[j] = vgetq_lane_u32::<0>(t57[0]);
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t55);
				} else {
					t51 = i407712e04a9c783a(l, lid0, live, x8, x5, 35u32);
				}
				x11 = t51;
				let t58: R<1> = R([vceqq_u32(x11[0], t6[0])]);
				let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
				if any(&t59) {
					let mut t60 = t59;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x5[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
						let t61 = splat(11u32);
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
						let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
						let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t67 = [0u32; 16];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 34u32);
							t67[j] = vgetq_lane_u32::<0>(t69[0]);
						}
						t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
					} else {
						t63 = i407712e04a9c783a(l, lid0, live, x8, x5, 34u32);
					}
					x12 = t63;
					let t70: R<1>;
					let t71 = bits(&live);
					if t71.count_ones() <= 2 {
						let t72 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
						let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t74 = [0u32; 16];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 36u32);
							t74[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
					} else {
						t70 = i407712e04a9c783a(l, lid0, live, x8, x5, 36u32);
					}
					x13 = t70;
					let t77: R<1> = R([vceqq_u32(x13[0], t6[0])]);
					let mut t78 = Z1;
					let t79: R<1> = R([vandq_u32(live[0], t77[0])]);
					let t80: R<1> = R([vbicq_u32(live[0], t77[0])]);
					{
						let t81 = Z1;
						t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
					}
					if any(&t80) {
						let t82: R<1>;
						let t83 = bits(&t80);
						if t83.count_ones() <= 2 {
							let t84 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
							let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
							let mut t86 = [0u32; 16];
							let mut t87 = t83;
							while t87 != 0 {
								let j = t87.trailing_zeros() as usize;
								t87 &= t87 - 1;
								let t88 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t84[16 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j]);
								t86[j] = vgetq_lane_u32::<0>(t88[0]);
							}
							t82 = core::mem::transmute::<[u32; 16], R<1>>(t86);
						} else {
							t82 = i35bdedd5006cfd63(l, lid0, t80, x8, x13);
						}
						t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
					}
					x14 = t78;
					let t89: R<1> = R([vceqq_u32(x12[0], t6[0])]);
					let mut t90 = Z1;
					let t91: R<1> = R([vandq_u32(live[0], t89[0])]);
					let t92: R<1> = R([vbicq_u32(live[0], t89[0])]);
					{
						let t93 = Z1;
						t90 = R([vbslq_u32(t91[0], t93[0], t90[0])]);
					}
					if any(&t92) {
						let t94: R<1>;
						let t95 = bits(&t92);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
							let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t98 = [0u32; 16];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t96[16 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = vgetq_lane_u32::<0>(t100[0]);
							}
							t94 = core::mem::transmute::<[u32; 16], R<1>>(t98);
						} else {
							t94 = i35bdedd5006cfd63(l, lid0, t92, x8, x12);
						}
						t90 = R([vbslq_u32(t92[0], t94[0], t90[0])]);
					}
					x15 = t90;
					let t101 = splat(35u32);
					let t102: R<1> = R([vceqq_u32(x14[0], t101[0])]);
					let t103: R<1> = R([vceqq_u32(x15[0], t101[0])]);
					let t104: R<1> = R([vorrq_u32(t102[0], t103[0])]);
					let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
					if any(&t105) {
						let t106: R<2>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
							let mut t109 = [0u32; 32];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t108[j]);
								let t112: u64 = t111 as u64;
								t109[j] = t112 as u32;
								t109[16 + j] = (t112 >> 32) as u32;
							}
							t106 = core::mem::transmute::<[u32; 32], R<2>>(t109);
						} else {
							let t113: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
							let t114: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
							let t115 = cat_w(lo(t113), lo(t114));
							let t116 = splat64(x0b as usize as u64) + t115;
							let t117 = cat_w(lo(t116), hi(t116));
							t106 = i2e36442fbb214c05(l, lid0, t105, t117, x11);
						}
						let t118 = ix_on(t105, t0);
						let t119 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t118, 288);
						let t120 = ne64(t106, t119);
						let t121: R<1> = R([vandq_u32(t105[0], t120[0])]);
						if any(&t121) {
							let mut t122 = t121;
							loop {
								let t123: R<1> = R([vceqq_u32(x14[0], t101[0])]);
								let mut t124 = Z1;
								let t125: R<1> = R([vandq_u32(t122[0], t123[0])]);
								let t126: R<1> = R([vbicq_u32(t122[0], t123[0])]);
								{
									t124 = R([vbslq_u32(t125[0], x13[0], t124[0])]);
								}
								{
									t124 = R([vbslq_u32(t126[0], x12[0], t124[0])]);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t122[0], t124[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
								let t127 = splat(20u32);
								res = R([vbslq_u32(t122[0], t127[0], res[0])]);
								live = R([vbicq_u32(live[0], t122[0])]);
								t122 = R([vandq_u32(t122[0], live[0])]);
								if any(&t122) {
									let t128 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t122 = R([vandq_u32(t122[0], t128[0])]);
								}
								if !any(&t122) { break; }
							}
						}
						let t129: R<1> = R([vandq_u32(t105[0], live[0])]);
						if any(&t129) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t129[0], x5[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
							res = R([vbslq_u32(t129[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t129[0])]);
						}
					}
					if any(&live) {
						let t130 = splat(31u32);
						let t131: R<1> = R([vceqq_u32(x14[0], t130[0])]);
						let t132 = splat(32u32);
						let t133: R<1> = R([vceqq_u32(x14[0], t132[0])]);
						let t134: R<1> = R([vorrq_u32(t131[0], t133[0])]);
						let t135: R<1> = R([vandq_u32(live[0], t134[0])]);
						let mut t136: R<1> = t134;
						if any(&t135) {
							let t137: R<2>;
							let t138 = bits(&t135);
							if t138.count_ones() <= 2 {
								let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
								let mut t140 = [0u32; 32];
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									let t142 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t139[j]);
									let t143: u64 = t142 as u64;
									t140[j] = t143 as u32;
									t140[16 + j] = (t143 >> 32) as u32;
								}
								t137 = core::mem::transmute::<[u32; 32], R<2>>(t140);
							} else {
								let t144: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
								let t145: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
								let t146 = cat_w(lo(t144), lo(t145));
								let t147 = splat64(x0b as usize as u64) + t146;
								let t148 = cat_w(lo(t147), hi(t147));
								t137 = i2e36442fbb214c05(l, lid0, t135, t148, x11);
							}
							let t149 = ix_on(t135, t0);
							let t150 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t149, 288);
							let t151 = eq64(t137, t150);
							t136 = R([vbslq_u32(t135[0], t151[0], t136[0])]);
						}
						let t152: R<1> = R([vandq_u32(live[0], t136[0])]);
						if any(&t152) {
							let t153: R<1> = R([vceqq_u32(x12[0], t6[0])]);
							let t154: R<1> = R([vandq_u32(t152[0], t153[0])]);
							if any(&t154) {
								let mut t155 = t154;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t155[0], x5[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
									let t156 = splat(12u32);
									res = R([vbslq_u32(t155[0], t156[0], res[0])]);
									live = R([vbicq_u32(live[0], t155[0])]);
									t155 = R([vandq_u32(t155[0], live[0])]);
									if any(&t155) {
										let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t155 = R([vandq_u32(t155[0], t157[0])]);
									}
									if !any(&t155) { break; }
								}
							}
							let t158: R<1> = R([vandq_u32(t152[0], live[0])]);
							if any(&t158) {
								let t159: R<1> = R([vceqq_u32(x14[0], t130[0])]);
								let t160: R<1> = R([vandq_u32(t158[0], t159[0])]);
								if any(&t160) {
									let t161: R<1>;
									let t162 = bits(&t160);
									if t162.count_ones() <= 2 {
										let t163 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
										let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
										let mut t165 = [0u32; 16];
										let mut t166 = t162;
										while t166 != 0 {
											let j = t166.trailing_zeros() as usize;
											t166 &= t166 - 1;
											let t167 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t163[16 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j], 39u32);
											t165[j] = vgetq_lane_u32::<0>(t167[0]);
										}
										t161 = core::mem::transmute::<[u32; 16], R<1>>(t165);
									} else {
										t161 = i407712e04a9c783a(l, lid0, t160, x8, x13, 39u32);
									}
									x16 = t161;
									let t168: R<1> = R([vceqq_u32(x16[0], t6[0])]);
									let t169: R<1> = R([vandq_u32(t160[0], t168[0])]);
									if any(&t169) {
										let mut t170 = t169;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t170[0], x13[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
											let t171 = splat(16u32);
											res = R([vbslq_u32(t170[0], t171[0], res[0])]);
											live = R([vbicq_u32(live[0], t170[0])]);
											t170 = R([vandq_u32(t170[0], live[0])]);
											if any(&t170) {
												let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t170 = R([vandq_u32(t170[0], t172[0])]);
											}
											if !any(&t170) { break; }
										}
									}
									let t173: R<1> = R([vandq_u32(t160[0], live[0])]);
									if any(&t173) {
										let t174 = ix_on(t173, t0);
										let t175 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t174, 288);
										let t176 = sx64(x3);
										let t177 = sx64(x4);
										let t178 = ix_on(t173, t0);
										let t179 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t178, 288);
										let t180: R<2>;
										let t181 = bits(&t173);
										if t181.count_ones() <= 2 {
											let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
											let mut t183 = [0u32; 32];
											let mut t184 = t181;
											while t184 != 0 {
												let j = t184.trailing_zeros() as usize;
												t184 &= t184 - 1;
												let t185 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t182[j]);
												let t186: u64 = t185 as u64;
												t183[j] = t186 as u32;
												t183[16 + j] = (t186 >> 32) as u32;
											}
											t180 = core::mem::transmute::<[u32; 32], R<2>>(t183);
										} else {
											let t187: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
											let t188: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
											let t189 = cat_w(lo(t187), lo(t188));
											let t190 = splat64(x0b as usize as u64) + t189;
											let t191 = cat_w(lo(t190), hi(t190));
											t180 = i2e36442fbb214c05(l, lid0, t173, t191, x16);
										}
										let t192 = cat_w(lo(x2), Z1);
										i62d8f00039284d42(l, lid0, t173, x1b, x1i, 1u32, t175, t192, t176, t177, t179, t180);
										let t193: R<1>;
										let t194 = bits(&t173);
										if t194.count_ones() <= 2 {
											let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
											let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
											let mut t197 = [0u32; 16];
											let mut t198 = t194;
											while t198 != 0 {
												let j = t198.trailing_zeros() as usize;
												t198 &= t198 - 1;
												let t199 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j], 30u32);
												t197[j] = vgetq_lane_u32::<0>(t199[0]);
											}
											t193 = core::mem::transmute::<[u32; 16], R<1>>(t197);
										} else {
											t193 = i407712e04a9c783a(l, lid0, t173, x8, x13, 30u32);
										}
										x17 = t193;
										let t200: R<1> = R([vcneq_u32(x17[0], t6[0])]);
										let t201: R<1> = R([vandq_u32(t173[0], t200[0])]);
										if any(&t201) {
											let mut t202 = t201;
											loop {
												x18 = i1087f0cebe2c78ff(l, lid0, t202, x0b, x0i, x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t203: R<1> = R([vcneq_u32(x18[0], t6[0])]);
												let t204: R<1> = R([vandq_u32(t202[0], t203[0])]);
												{
													res = R([vbslq_u32(t204[0], x18[0], res[0])]);
													live = R([vbicq_u32(live[0], t204[0])]);
												}
												t202 = R([vandq_u32(t202[0], live[0])]);
												if any(&t202) {
													let t205 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t202 = R([vandq_u32(t202[0], t205[0])]);
												}
												if !any(&t202) { break; }
											}
										}
									}
								}
								let t206: R<1> = R([vbicq_u32(t158[0], t159[0])]);
								if any(&t206) {
									let t207: R<1>;
									let t208 = bits(&t206);
									if t208.count_ones() <= 2 {
										let t209 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
										let t210 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
										let mut t211 = [0u32; 16];
										let mut t212 = t208;
										while t212 != 0 {
											let j = t212.trailing_zeros() as usize;
											t212 &= t212 - 1;
											let t213 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
											t211[j] = vgetq_lane_u32::<0>(t213[0]);
										}
										t207 = core::mem::transmute::<[u32; 16], R<1>>(t211);
									} else {
										t207 = i407712e04a9c783a(l, lid0, t206, x8, x13, 35u32);
									}
									x19 = t207;
									let t214: R<1> = R([vceqq_u32(x19[0], t6[0])]);
									let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
									if any(&t215) {
										let mut t216 = t215;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t216[0], x13[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
											let t217 = splat(17u32);
											res = R([vbslq_u32(t216[0], t217[0], res[0])]);
											live = R([vbicq_u32(live[0], t216[0])]);
											t216 = R([vandq_u32(t216[0], live[0])]);
											if any(&t216) {
												let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t216 = R([vandq_u32(t216[0], t218[0])]);
											}
											if !any(&t216) { break; }
										}
									}
									let t219: R<1> = R([vandq_u32(t206[0], live[0])]);
									if any(&t219) {
										let t220 = ix_on(t219, t0);
										let t221 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t220, 288);
										let t222 = sx64(x3);
										let t223 = sx64(x4);
										let t224 = ix_on(t219, t0);
										let t225 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t224, 288);
										let t226: R<2>;
										let t227 = bits(&t219);
										if t227.count_ones() <= 2 {
											let t228 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
											let mut t229 = [0u32; 32];
											let mut t230 = t227;
											while t230 != 0 {
												let j = t230.trailing_zeros() as usize;
												t230 &= t230 - 1;
												let t231 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t228[j]);
												let t232: u64 = t231 as u64;
												t229[j] = t232 as u32;
												t229[16 + j] = (t232 >> 32) as u32;
											}
											t226 = core::mem::transmute::<[u32; 32], R<2>>(t229);
										} else {
											let t233: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
											let t234: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
											let t235 = cat_w(lo(t233), lo(t234));
											let t236 = splat64(x0b as usize as u64) + t235;
											let t237 = cat_w(lo(t236), hi(t236));
											t226 = i2e36442fbb214c05(l, lid0, t219, t237, x19);
										}
										let t238 = cat_w(lo(x2), Z1);
										i62d8f00039284d42(l, lid0, t219, x1b, x1i, 1u32, t221, t238, t222, t223, t225, t226);
										x20 = 0u32;
										let mut t239 = t219;
										loop {
											let t240 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t239 = R([vandq_u32(t239[0], t240[0])]);
											if !any(&t239) { break; }
											let t241: u32;
											if ((x20) == (0u32)) {
												t241 = 34u32;
											} else {
												t241 = 36u32;
											}
											let t242: R<1>;
											let t243 = bits(&t239);
											if t243.count_ones() <= 2 {
												let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
												let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
												let mut t246 = [0u32; 16];
												let mut t247 = t243;
												while t247 != 0 {
													let j = t247.trailing_zeros() as usize;
													t247 &= t247 - 1;
													let t248 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t244[16 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], t241);
													t246[j] = vgetq_lane_u32::<0>(t248[0]);
												}
												t242 = core::mem::transmute::<[u32; 16], R<1>>(t246);
											} else {
												t242 = i407712e04a9c783a(l, lid0, t239, x8, x13, t241);
											}
											x21 = t242;
											let t249: R<1> = R([vceqq_u32(x21[0], t6[0])]);
											let t250: R<1> = R([vandq_u32(t239[0], t249[0])]);
											if any(&t250) {
												let mut t251 = t250;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t251[0], x13[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
													let t252 = splat(18u32);
													res = R([vbslq_u32(t251[0], t252[0], res[0])]);
													live = R([vbicq_u32(live[0], t251[0])]);
													t251 = R([vandq_u32(t251[0], live[0])]);
													if any(&t251) {
														let t253 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t251 = R([vandq_u32(t251[0], t253[0])]);
													}
													if !any(&t251) { break; }
												}
											}
											let t254: R<1> = R([vandq_u32(t239[0], live[0])]);
											if any(&t254) {
												let t255 = ix_on(t254, t0);
												let t256 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t255, 288);
												let t257 = sx64(x3);
												let t258 = sx64(x4);
												let t259 = cat_w(lo(x2), Z1);
												let t260 = splat64((x20 as i64) as u64);
												let t261 = cat_w(lo(x21), Z1);
												i62d8f00039284d42(l, lid0, t254, x1b, x1i, 2u32, t256, t259, t257, t258, t260, t261);
												let mut t262 = t254;
												loop {
													x22 = i548dc8ed27a3044b(l, lid0, t262, x0b, x0i, x1b, x1i, x21, &mut (*x7));
													let t263: R<1> = R([vcneq_u32(x22[0], t6[0])]);
													let t264: R<1> = R([vandq_u32(t262[0], t263[0])]);
													{
														res = R([vbslq_u32(t264[0], x22[0], res[0])]);
														live = R([vbicq_u32(live[0], t264[0])]);
													}
													t262 = R([vandq_u32(t262[0], live[0])]);
													if any(&t262) {
														let t265 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t262 = R([vandq_u32(t262[0], t265[0])]);
													}
													if !any(&t262) { break; }
												}
											}
											let t266: R<1> = R([vandq_u32(t239[0], live[0])]);
											let t267 = x20;
											x20 = x20.wrapping_add(1u32);
											t239 = R([vandq_u32(t239[0], live[0])]);
										}
									}
								}
								let t268: R<1> = R([vandq_u32(t158[0], live[0])]);
								if any(&t268) {
									let t269 = ix_on(t268, t0);
									let t270 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t269, 288);
									let t271 = sx64(x3);
									let t272 = sx64(x4);
									let t273 = cat_w(lo(x2), Z1);
									let t274 = splat64(((-1i32) as i64) as u64);
									let t275 = cat_w(lo(x12), Z1);
									i62d8f00039284d42(l, lid0, t268, x1b, x1i, 2u32, t270, t273, t271, t272, t274, t275);
									let t276 = i548dc8ed27a3044b(l, lid0, t268, x0b, x0i, x1b, x1i, x12, &mut (*x7));
									res = R([vbslq_u32(t268[0], t276[0], res[0])]);
									live = R([vbicq_u32(live[0], t268[0])]);
								}
							}
						}
						if any(&live) {
							let t277 = ix_on(live, t0);
							let t278 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t277, 288);
							let t279 = sx64(x3);
							let t280 = sx64(x4);
							let t281 = ix_on(live, t0);
							let t282 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t281, 288);
							let t283: R<2>;
							let t284 = bits(&live);
							if t284.count_ones() <= 2 {
								let t285 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
								let mut t286 = [0u32; 32];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t285[j]);
									let t289: u64 = t288 as u64;
									t286[j] = t289 as u32;
									t286[16 + j] = (t289 >> 32) as u32;
								}
								t283 = core::mem::transmute::<[u32; 32], R<2>>(t286);
							} else {
								let t290: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
								let t291: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
								let t292 = cat_w(lo(t290), lo(t291));
								let t293 = splat64(x0b as usize as u64) + t292;
								let t294 = cat_w(lo(t293), hi(t293));
								t283 = i2e36442fbb214c05(l, lid0, live, t294, x11);
							}
							let t295 = cat_w(lo(x2), Z1);
							i62d8f00039284d42(l, lid0, live, x1b, x1i, 1u32, t278, t295, t279, t280, t282, t283);
							x23 = 0u32;
							let mut t296 = live;
							loop {
								let t297 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t296 = R([vandq_u32(t296[0], t297[0])]);
								if !any(&t296) { break; }
								let t298: R<1>;
								if ((x23) == (0u32)) {
									t298 = x12;
								} else {
									t298 = x13;
								}
								x24 = t298;
								let t299: R<1> = R([vceqq_u32(x24[0], t6[0])]);
								let t300: R<1> = R([vandq_u32(t296[0], t299[0])]);
								if any(&t300) {
									let mut t301 = t300;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t301[0], x5[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
										let t302 = splat(12u32);
										res = R([vbslq_u32(t301[0], t302[0], res[0])]);
										live = R([vbicq_u32(live[0], t301[0])]);
										t301 = R([vandq_u32(t301[0], live[0])]);
										if any(&t301) {
											let t303 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t301 = R([vandq_u32(t301[0], t303[0])]);
										}
										if !any(&t301) { break; }
									}
								}
								let t304: R<1> = R([vandq_u32(t296[0], live[0])]);
								if any(&t304) {
									let t305 = ix_on(t304, t0);
									let t306 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t305, 288);
									let t307 = sx64(x3);
									let t308 = sx64(x4);
									let t309 = cat_w(lo(x2), Z1);
									let t310 = splat64((x23 as i64) as u64);
									let t311 = cat_w(lo(x24), Z1);
									i62d8f00039284d42(l, lid0, t304, x1b, x1i, 2u32, t306, t309, t307, t308, t310, t311);
									let mut t312 = t304;
									loop {
										x25 = i548dc8ed27a3044b(l, lid0, t312, x0b, x0i, x1b, x1i, x24, &mut (*x7));
										let t313: R<1> = R([vcneq_u32(x25[0], t6[0])]);
										let t314: R<1> = R([vandq_u32(t312[0], t313[0])]);
										{
											res = R([vbslq_u32(t314[0], x25[0], res[0])]);
											live = R([vbicq_u32(live[0], t314[0])]);
										}
										t312 = R([vandq_u32(t312[0], live[0])]);
										if any(&t312) {
											let t315 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t312 = R([vandq_u32(t312[0], t315[0])]);
										}
										if !any(&t312) { break; }
									}
								}
								let t316: R<1> = R([vandq_u32(t296[0], live[0])]);
								let t317 = x23;
								x23 = x23.wrapping_add(1u32);
								t296 = R([vandq_u32(t296[0], live[0])]);
							}
							if any(&live) {
								res = R([vbslq_u32(live[0], t6[0], res[0])]);
								live = R([vbicq_u32(live[0], live[0])]);
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `ch_pv_head_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf96ffcdaae2c774(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32;
	if ((a0) == (2u32)) {
		let t1 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, a1, 4u32);
		t0 = t1.wrapping_shl(25u32 as u32);
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `docs_seal`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `due_to_merge`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1516f91b8819a19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = i23fa898e87babca6(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = iccf92246b536d40a(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie17388d5c55e7aaa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i05d971dbe78ad06f(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `wn_laid`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie183ab45b5b0188a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(352u64);
	let t1 = lda_u64(t0, live);
	res = ne64(t1, splat64(0u64));
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1eeaa6b4dd15968(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t4, 56);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `consolidate_encplan_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1fec8637276fbaf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `wv_cemit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2140dcbbf341af0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<2>, x8: R<1>, mut x9: R<1>) -> R<1> {
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(x3) {
		res = i4f478a473be8b1f3(l, lid0, live, x0b, x0i, x1, x4, x5, x7, x8, x9);
		return res;
	}
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = i6b371e870e33c626(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x10 = R([vsubq_u32(t3[0], t4[0])]);
	let t5 = i7d10cabd64bf9f34(l, lid0, live, x0b, x0i, x1, x10);
	let t6: R<1> = R([vmvnq_u32(t5[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 144);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 144);
		let t13 = i8397c2d7e5343f27(l, lid0, t7, t10, t12, x2, x6, x4, x10);
		let t14 = idda43aad72d35c2b(l, lid0, t7, x0b, x0i, x1, x10);
		let t15 = eq64(t13, t14);
		t8 = R([vbslq_u32(t7[0], t15[0], t8[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t16) {
		let t17: R<1>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t25 = [0u32; 16];
			let mut t26 = t18;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t19[j], t20[j], t21[j] as i32, ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t24[j]);
				t25[j] = t27;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t17 = i4f478a473be8b1f3(l, lid0, t16, x0b, x0i, x1, x4, x5, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t16[0], t17[0], x9[0])]);
	}
	let t28 = i7e59cb02d0cd7ac8(l, lid0, live, x0b, x0i, x1);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	let mut t30: R<1> = t28;
	if any(&t29) {
		let t31: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t32: R<1>;
		let t33 = bits(&t29);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t34[j], 2u32, t35[j] as i32);
				t36[j] = t38;
			}
			t32 = core::mem::transmute::<[u32; 16], R<1>>(t36);
		} else {
			let t39 = splat(2u32);
			t32 = ifb2ef948ef033061(l, lid0, t29, x0b, x0i, x2, t39, t31);
		}
		let t40 = i66a68d552a39bd99(l, lid0, t29, x0b, x0i, x1, x2, t32, x6, x4);
		let t41: R<1> = R([vmvnq_u32(t40[0])]);
		t30 = R([vbslq_u32(t29[0], t41[0], t30[0])]);
	}
	let t42: R<1> = R([vandq_u32(live[0], t30[0])]);
	if any(&t42) {
		let t43 = splat(1073741824u32);
		let t44: R<1> = R([vorrq_u32(x4[0], t43[0])]);
		let t45: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t46: R<1>;
		let t47 = bits(&t42);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t54 = [0u32; 16];
			let mut t55 = t47;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t48[j], t49[j], t50[j] as i32, ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
				t54[j] = t56;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t46 = i4f478a473be8b1f3(l, lid0, t42, x0b, x0i, x1, t44, t45, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t42[0], t46[0], x9[0])]);
	}
	res = x9;
	return res;
}

/// `wn_gfind`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2aff8f1643826b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5 = [[0u8; 136]; 16];
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i8dd9a45872524970(l, lid0, live, x0);
	let mut t1 = splat(if !t0 { u32::MAX } else { 0 });
	if !(!(t0)) {
		let t2 = i10464fd7240d0ad5(l, lid0, live, x0, 0u32);
		let t3 = splat(t2);
		t1 = R([vcgtq_u32(x4[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136));
				let t13 = i4efa26a845fecaf2(l, lid0, x0, x1, t8[j], t9[j], 0i32 != 0, 0i64, t12);
				t10[j] = t13;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			let t15 = splat64(0i64 as u64);
			t6 = ia4a83651cf6a2e51(l, lid0, live, t14, x1, x2, x4, 0i32 != 0, t15, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t6;
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136));
				let t23 = i2d6e439a1cf63473(l, lid0, x0, 0u32, t18[j], t22, t19[j]);
				t20[j] = t23;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t24 = splat64(x0 as usize as u64);
			t16 = i52717e0422e25639(l, lid0, live, t24, 0u32, x3, x5.as_mut_ptr() as *const u8, 0u32, x6);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `k0_pass_stmts_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d6acc21f2ca27b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaa8c180823c6c972(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa8c180823c6c972(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2db4aaf9b252967(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = splat(254u32);
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if a0 != 4294967295u32 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if986febe73480bcd(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[16 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			t7 = i09c36d37cf507543(l, lid0, t6, x0, x1);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t13 = i548c6744b9d0190b(l, lid0, live, x0, x1);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t13[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f9603e21f5946c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `wv_port`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie34216521aacd4f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i922966a7114d56f3(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat64(x0 as usize as u64);
	let t6 = splat(x4);
	x7 = i3268e3e4b94dcb0a(l, lid0, live, t5, t4, t6);
	let t7 = splat64(x2 as usize as u64);
	let t8 = splat(2u32);
	let t9 = i5eb6b67aede8ef98(l, lid0, live, t7, x3, t8);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x2 as *const u8, t10, 1);
	let t12 = splat(0i32 as u32);
	let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t12[0]))]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	let mut t15: R<1> = t13;
	if any(&t14) {
		let t16: R<1>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i9955ade50ad9164a(l, lid0, splat(u32::MAX), x0, x1, x2, t18[j], x4);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t16 = i22d4d0b5a2ee8b7b(l, lid0, t14, x0, x1, x2, x3, x4);
		}
		let t22 = splat(4294967295u32);
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		t15 = R([vbslq_u32(t14[0], t23[0], t15[0])]);
	}
	let t24: R<1> = R([vandq_u32(live[0], t15[0])]);
	let mut t25: R<1> = t15;
	if any(&t24) {
		let t26: R<1>;
		let t27 = bits(&t24);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i5b157b12ed25e48f(l, lid0, splat(u32::MAX), x0, t28[j]);
				t29[j] = if t31 { u32::MAX } else { 0 };
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = i4abf703d0837b218(l, lid0, t24, x0, x7);
		}
		let t32: R<1> = R([vmvnq_u32(t26[0])]);
		t25 = R([vbslq_u32(t24[0], t32[0], t25[0])]);
	}
	let t33: R<1> = R([vandq_u32(live[0], t25[0])]);
	let mut t34: R<1> = t25;
	if any(&t33) {
		let t35: R<1>;
		let t36 = bits(&t33);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, t37[j]);
				t38[j] = if t40 { u32::MAX } else { 0 };
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = ib5adf6aca5ead13e(l, lid0, t33, x0, x7);
		}
		let t41: R<1> = R([vmvnq_u32(t35[0])]);
		t34 = R([vbslq_u32(t33[0], t41[0], t34[0])]);
	}
	x8 = t34;
	let mut t42 = Z1;
	let t43: R<1> = R([vandq_u32(live[0], x8[0])]);
	let t44: R<1> = R([vbicq_u32(live[0], x8[0])]);
	{
		let t45 = splat(2147483648u32);
		t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
	}
	{
		t42 = R([vbslq_u32(t44[0], t1[0], t42[0])]);
	}
	res = R([vorrq_u32(x6[0], t42[0])]);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie34710de0f76126b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = id11e8c81a2e6e6b9(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36bf6286a20b857(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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

/// `wv_wclaim`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3b57b2d3cdfd9e1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: u32, x10: u32, x11: &mut [R<1>; 6]) -> R<1> {
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = splat(3u32);
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x8, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
	let t6 = splat(6u32);
	let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ib93c5a5d74924226(l, lid0, t8, x1, x4, x6, x8, x9, x10, &mut (*x11));
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		t9 = R([vbslq_u32(t8[0], t11[0], t9[0])]);
	}
	let t12: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t13 = splat(4294967295u32);
		res = R([vbslq_u32(t12[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t16[j], 0u32);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x6 as usize as u64);
			let t21 = Z1;
			t14 = i5eb6b67aede8ef98(l, lid0, live, t20, x8, t21);
		}
		let t22 = ix_on(live, t14);
		let t23 = ld_u32(x6 as *const u8, t22, 1);
		let t24: R<1>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
			let mut t27 = [0u32; 16];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t26[j], x9);
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			let t31 = splat(x9);
			t24 = i3268e3e4b94dcb0a(l, lid0, live, t30, t23, t31);
		}
		x12 = t24;
		x13 = ie81fed4384b6b53a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x12, (*x11)[1], (*x11)[4], x9, x10);
		let t32 = splat(4294967295u32);
		let t33: R<1> = R([vcneq_u32(x13[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		let mut t35: R<1> = t33;
		if any(&t34) {
			let t36: R<1>;
			let t37 = bits(&t34);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t38[j], 0u32);
					t39[j] = t41;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				t36 = i3454b666cfa3062e(l, lid0, t34, x7, x13, 0u32);
			}
			let t42 = ix_on(t34, t36);
			let t43 = ld_u32(x7 as *const u8, t42, 1);
			let t44 = splat(1u32);
			let t45: R<1> = R([vaddq_u32(x8[0], t44[0])]);
			let t46: R<1> = R([vceqq_u32(t43[0], t45[0])]);
			t35 = R([vbslq_u32(t34[0], t46[0], t35[0])]);
		}
		let mut t47 = Z1;
		let t48: R<1> = R([vandq_u32(live[0], t35[0])]);
		let t49: R<1> = R([vbicq_u32(live[0], t35[0])]);
		{
			t47 = R([vbslq_u32(t48[0], x13[0], t47[0])]);
		}
		{
			t47 = R([vbslq_u32(t49[0], t32[0], t47[0])]);
		}
		res = R([vbslq_u32(live[0], t47[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ca8e513f38f25e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 16] {
	let mut x2 = [[0u8; 80]; 16];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = i9f1df5d194b99a0f(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `probe_built`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3cc1f49ad7e4e5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t9 = [0u32; 32];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = id2125bb75ce53e17(l, lid0, splat(u32::MAX), x0, t6[j], (t7[16 + j] as u64) << 32 | t7[j] as u64, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t4 = i51e18dc31a715d4e(l, lid0, t3, x0, x1, x2, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t12 = live;
		loop {
			let t13 = splat(4294967295u32);
			let t14: R<1> = R([vcneq_u32(x6[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = splat64(x0 as usize as u64);
			let t16 = i134db8613b1ab0de(l, lid0, t12, t15, x6);
			let t17 = x5 + splat64(1u64);
			x5 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], x5[r])));
			let t18: R<1>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t22 = [0u32; 16];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t25 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t24, (t20[16 + j] as u64) << 32 | t20[j] as u64, t21[j]);
					t22[j] = if t25 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t18 = i7c4a209fa4d65fa7(l, lid0, t12, t16.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t26: R<1> = R([vmvnq_u32(t18[0])]);
			let t27: R<1> = R([vandq_u32(t12[0], t26[0])]);
			if any(&t27) {
				let t28 = iota(0u32);
				let t29 = ix_on(t27, t28);
				let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t29, 80);
				let t31 = ix_on(t27, t28);
				let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 80);
				let t33: R<1> = R([vsubq_u32(t30[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] + cat_w(t34, Z1);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t27[0], t35[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
			}
			let t36 = iota(0u32);
			let t37 = ix_on(t12, t36);
			x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t37, 80);
			let t38: R<1> = R([vandq_u32(t12[0], live[0])]);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_atomic_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d0a506c9f3ffaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = i7de927e637aaac8c(l, lid0, t15, x3, x5, t20);
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `delta_r64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4051d8ded6a0e11(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4271d779e47ac9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `k0_pass_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie455c9b78b38a967(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, x2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	res = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	return res;
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie48d075a382fb305(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = icd8e507a95feb1e1(l, lid0, live, x0, x1);
	let t0 = splat(15u32);
	let t1 = i598495a9c52a294f(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4b196a2e445eda3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i281cbd7100125034(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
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

/// `sk_rho`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4bbd2ef4cb219d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: u64 = (t4[16 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[16 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `wv_xhash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4caac471591f8f4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x11 = Z1;
	let mut x13 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x11 = R([veorq_u32(t0[0], x10[0])]);
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x9[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = i566a51af3799faba(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<1> = R([x13[0]]);
		let t6: R<1> = R([veorq_u32(x11[0], t5[0])]);
		let t7 = splat(2246822519u32);
		let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
		x11 = R([vbslq_u32(t1[0], t8[0], x11[0])]);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<1> = R([t9[0]]);
		let t11: R<1> = R([veorq_u32(x11[0], t10[0])]);
		let t12 = splat(3266489917u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		x11 = R([vbslq_u32(t1[0], t13[0], x11[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x11[0], t16[0])]);
	return res;
}

/// `consolidate_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4ffb1111e92134f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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

/// `rg_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie57d447be6cd1457(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(234881024u32);
	let t6: R<1> = R([vandq_u32(t4[0], t5[0])]);
	x5 = R([vshlq_u32(t6[0], vnegq_s32(vdupq_n_s32((25u32 & 31) as i32)))]);
	let t7 = Z1;
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = x1;
		x7 = 0u32;
		let mut t11 = live;
		loop {
			let t12 = splat(x7);
			let t13: R<1> = R([vcltq_u32(t12[0], x5[0])]);
			t11 = R([vandq_u32(t11[0], t13[0])]);
			if !any(&t11) { break; }
			let t14: R<1>;
			let t15 = bits(&t11);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t18 = [0u32; 16];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib9e2100fcd583f28(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j]);
					t18[j] = t20;
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
			} else {
				t14 = i5c19617aed58d7aa(l, lid0, t11, x0, x6);
			}
			x6 = R([vbslq_u32(t11[0], t14[0], x6[0])]);
			let t21: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t22 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x6[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		let t23 = i96f3633c2d7f7c62(l, lid0, live, x0, x1, x6, &mut (*x3), &mut (*x4));
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie602c99a527ef66b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	x1 = 63u64.wrapping_sub(t0 as u64);
	x2 = x0.wrapping_shl(30u64 as u32).wrapping_shr(x1 as u32);
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		x2 = x2.wrapping_mul(x2).wrapping_shr(30u64 as u32);
		x3 = x3.wrapping_shl(1u64 as u32);
		if ((x2) >= ((1u64).wrapping_shl((31u64) as u32))) {
			x2 = x2.wrapping_shr(1u64 as u32);
			x3 = x3 | 1u64;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x1.wrapping_shl(30u64 as u32) | x3;
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie607bbebe758a2a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6_12);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wave_head_settle_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie61ba499ca8c6030(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x23 = [[0u8; 24]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37] = [Z1; 15];
	let [mut x30, mut x31, mut x38] = [Z2; 3];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16 = splat(1610612737u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z1;
			let t21 = i5eb6b67aede8ef98(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = i3268e3e4b94dcb0a(l, lid0, live, t24, t23, t25);
			x20 = i22d4d0b5a2ee8b7b(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = ie34216521aacd4f2(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = ie9b6294900e29a40(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32, t28);
			let t30 = i634264cdb1db0125(l, lid0, live, x11, x14, x15, t0, x17, x18, x23.as_mut_ptr() as *const u8, 0u32);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 32];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t37: u64 = t36 as usize as u64;
						t34[j] = t37 as u32;
						t34[16 + j] = (t37 >> 32) as u32;
					}
					t32 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38 = i23fa898e87babca6(l, lid0, t31, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t32 = splat64(t38 as usize as u64);
				}
				let t39 = i7593ea5e89ad55b0(l, lid0, t31, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t32, t0, x19, x21, x23.as_mut_ptr() as *const u8, 0u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17, x18);
				let t40: R<1> = R([vmvnq_u32(t39[0])]);
				let t41: R<1> = R([vandq_u32(t31[0], t40[0])]);
				{
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 32];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t47: u64 = t46 as usize as u64;
							t44[j] = t47 as u32;
							t44[16 + j] = (t47 >> 32) as u32;
						}
						t42 = core::mem::transmute::<[u32; 32], R<2>>(t44);
					} else {
						let t48 = i23fa898e87babca6(l, lid0, t41, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t42 = splat64(t48 as usize as u64);
					}
					i0d994228bff00758(l, lid0, t41, t42, arg5, 3u32);
				}
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			if any(&live) {
				let t49 = i4abf703d0837b218(l, lid0, live, x11, x19);
				let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
				if any(&t50) {
					x24 = i64463e228f406e83(l, lid0, t50, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
					let t51: R<1>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t53[j]);
							t54[j] = t56;
						}
						t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
					} else {
						t51 = ifbdf1c5eaa55e07d(l, lid0, t50, x11, x19);
					}
					x25 = t51;
					let t57: R<1>;
					let t58 = bits(&t50);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t59[j] = vgetq_lane_u32::<0>(t61[0]);
						}
						t57 = core::mem::transmute::<[u32; 16], R<1>>(t59);
					} else {
						t57 = i07d0154cb42a5f54(l, lid0, t50, x11, x14, x15, t0, x17);
					}
					x26 = t57;
					let t62 = splat(4294967295u32);
					let t63: R<1> = R([vceqq_u32(x26[0], t62[0])]);
					let mut t64 = Z1;
					let t65: R<1> = R([vandq_u32(t50[0], t63[0])]);
					let t66: R<1> = R([vbicq_u32(t50[0], t63[0])]);
					{
						t64 = R([vbslq_u32(t65[0], t62[0], t64[0])]);
					}
					if any(&t66) {
						let t67: R<1>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t70 = [0u32; 16];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t69[j], 2u32);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
						} else {
							let t73 = splat64(x14 as usize as u64);
							t67 = i5fc9e3d704c246fd(l, lid0, t66, t73, x26, 2u32);
						}
						t64 = R([vbslq_u32(t66[0], t67[0], t64[0])]);
					}
					x27 = t64;
					x28 = i839886fbcd4be0ab(l, lid0, t50, arg0, x16, x24, x25, x27);
					let t74: R<1> = R([vceqq_u32(x28[0], t62[0])]);
					let mut t75 = Z2;
					let t76: R<1> = R([vandq_u32(t50[0], t74[0])]);
					let t77: R<1> = R([vbicq_u32(t50[0], t74[0])]);
					{
						let t78 = splat64(0i64 as u64);
						t75 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t78[r], t75[r])));
					}
					if any(&t77) {
						let t79 = splat64(arg0 as usize as u64);
						let t80 = i35c2d45e0abb7129(l, lid0, t77, t79, x27, x28, x25);
						t75 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t80[r], t75[r])));
					}
					let t81: R<1>;
					let t82 = bits(&t50);
					if t82.count_ones() <= 2 {
						let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t84 = [0u32; 16];
						let mut t85 = t82;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t83[j]);
							t84[j] = t86;
						}
						t81 = core::mem::transmute::<[u32; 16], R<1>>(t84);
					} else {
						t81 = ibd061457d81b382a(l, lid0, t50, x16, x24);
					}
					let t87 = splat(8u32);
					let t88: R<1> = R([vmulq_u32(t87[0], x25[0])]);
					let t89: R<1> = R([vaddq_u32(t81[0], t88[0])]);
					let t90 = words1(t89);
					stj_u64(t50, t75, |j| (x16 as *mut u8).add(t90[j] as usize * 1));
					let t91: R<2>;
					let t92 = bits(&t50);
					if t92.count_ones() <= 2 {
						let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t94 = [0u32; 32];
						let mut t95 = t92;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x16, t93[j]);
							let t97: u64 = t96 as u64;
							t94[j] = t97 as u32;
							t94[16 + j] = (t97 >> 32) as u32;
						}
						t91 = core::mem::transmute::<[u32; 32], R<2>>(t94);
					} else {
						t91 = i3428aa567cd1dffa(l, lid0, t50, x16, x24);
					}
					let t98 = eq64(t91, splat64(0i64 as u64));
					let t99: R<1> = R([vandq_u32(t50[0], t98[0])]);
					{
						let t100: R<1>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 16];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t102[j] = t104;
							}
							t100 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							let t105 = splat64(x15 as usize as u64);
							t100 = i5eb6b67aede8ef98(l, lid0, t99, t105, t0, t12);
						}
						let t106 = splat(1879048190u32);
						let t107 = words1(t100);
						stj_u32(t99, t106, |j| (x15 as *mut u8).add(t107[j] as usize * 1));
					}
				}
				let t108: R<1> = R([vbicq_u32(live[0], t49[0])]);
				if any(&t108) {
					let t109 = splat(4294967295u32);
					let t110: R<1> = R([vcneq_u32(x20[0], t109[0])]);
					let t111: R<1> = R([vandq_u32(t108[0], t110[0])]);
					if any(&t111) {
						x29 = i64463e228f406e83(l, lid0, t111, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
						let t112: R<1>;
						let t113 = bits(&t111);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
							let mut t115 = [0u32; 16];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t114[j]);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
						} else {
							let t118 = splat64(x11 as usize as u64);
							t112 = i6b371e870e33c626(l, lid0, t111, t118, x19);
						}
						x30 = ided61ca77ca94c2b(l, lid0, t111, arg0, x14, x16, x29, t112, x20);
						let t119 = splat(4u32);
						let t120: R<1> = R([vmulq_u32(t119[0], x29[0])]);
						let t121 = splat(1u32);
						let t122: R<1> = R([vaddq_u32(t120[0], t121[0])]);
						let t123: R<1> = R([vmulq_u32(t119[0], t122[0])]);
						let t124 = splat(384u32);
						let t125: R<1> = R([vaddq_u32(t124[0], t123[0])]);
						let t126 = ix_on(t111, t125);
						let t127 = ld_u32(x16 as *const u8, t126, 1);
						let t128 = sx64(t127);
						x31 = x30 + t128;
						let t129 = lt64s(x31, splat64(0i64 as u64));
						let t130: R<1> = R([vandq_u32(t111[0], t129[0])]);
						if any(&t130) {
							let t131: R<2>;
							let t132 = bits(&t130);
							if t132.count_ones() <= 2 {
								let mut t133 = [0u32; 32];
								let mut t134 = t132;
								while t134 != 0 {
									let j = t134.trailing_zeros() as usize;
									t134 &= t134 - 1;
									let t135 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t136: u64 = t135 as usize as u64;
									t133[j] = t136 as u32;
									t133[16 + j] = (t136 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 32], R<2>>(t133);
							} else {
								let t137 = i23fa898e87babca6(l, lid0, t130, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t131 = splat64(t137 as usize as u64);
							}
							i0d994228bff00758(l, lid0, t130, t131, arg5, 3u32);
							live = R([vbicq_u32(live[0], t130[0])]);
						}
						let t138: R<1> = R([vandq_u32(t111[0], live[0])]);
						if any(&t138) {
							let t139: R<1> = R([x30[0]]);
							let t140: R<1> = R([vmulq_u32(t119[0], x29[0])]);
							let t141 = splat(2u32);
							let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
							let t143: R<1> = R([vmulq_u32(t119[0], t142[0])]);
							let t144: R<1> = R([vaddq_u32(t124[0], t143[0])]);
							let t145 = words1(t144);
							stj_u32(t138, t139, |j| (x16 as *mut u8).add(t145[j] as usize * 1));
							let t146 = eq64(x30, splat64(0i64 as u64));
							let t147 = eq64(x31, splat64(0i64 as u64));
							let t148: R<1> = R([vshrq_n_u32::<31>(t146[0])]);
							let t149: R<1> = R([vshrq_n_u32::<31>(t147[0])]);
							let t150: R<1> = R([vceqq_u32(t148[0], t149[0])]);
							let t151: R<1> = R([vandq_u32(t138[0], t150[0])]);
							{
								let t152: R<1>;
								let t153 = bits(&t151);
								if t153.count_ones() <= 2 {
									let mut t154 = [0u32; 16];
									let mut t155 = t153;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										let t156 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
										t154[j] = t156;
									}
									t152 = core::mem::transmute::<[u32; 16], R<1>>(t154);
								} else {
									let t157 = splat64(x15 as usize as u64);
									t152 = i5eb6b67aede8ef98(l, lid0, t151, t157, t0, t12);
								}
								let t158 = splat(1879048190u32);
								let t159 = words1(t152);
								stj_u32(t151, t158, |j| (x15 as *mut u8).add(t159[j] as usize * 1));
							}
						}
					}
					let t160: R<1> = R([vbicq_u32(t108[0], t110[0])]);
					if any(&t160) {
						let t161: R<1>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let mut t163 = [0u32; 16];
							let mut t164 = t162;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
								t163[j] = t165;
							}
							t161 = core::mem::transmute::<[u32; 16], R<1>>(t163);
						} else {
							let t166 = splat64(x15 as usize as u64);
							let t167 = splat(2u32);
							t161 = i5eb6b67aede8ef98(l, lid0, t160, t166, t0, t167);
						}
						let t168 = ix_on(t160, t161);
						let t169 = ld_u32(x15 as *const u8, t168, 1);
						let t170 = splat(0i32 as u32);
						let t171: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t169[0]), vreinterpretq_s32_u32(t170[0]))]);
						let t172: R<1> = R([vandq_u32(t160[0], t171[0])]);
						let mut t173: R<1> = t171;
						if any(&t172) {
							let t174: R<1>;
							let t175 = bits(&t172);
							if t175.count_ones() <= 2 {
								let mut t176 = [0u32; 16];
								let mut t177 = t175;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
									t176[j] = vgetq_lane_u32::<0>(t178[0]);
								}
								t174 = core::mem::transmute::<[u32; 16], R<1>>(t176);
							} else {
								t174 = i07d0154cb42a5f54(l, lid0, t172, x11, x14, x15, t0, x17);
							}
							let t179: R<1> = R([vcneq_u32(t174[0], t109[0])]);
							t173 = R([vbslq_u32(t172[0], t179[0], t173[0])]);
						}
						let t180: R<1> = R([vandq_u32(t160[0], t173[0])]);
						if any(&t180) {
							let t181: R<1>;
							let t182 = bits(&t180);
							if t182.count_ones() <= 2 {
								let mut t183 = [0u32; 16];
								let mut t184 = t182;
								while t184 != 0 {
									let j = t184.trailing_zeros() as usize;
									t184 &= t184 - 1;
									let t185 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
									t183[j] = vgetq_lane_u32::<0>(t185[0]);
								}
								t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
							} else {
								t181 = i07d0154cb42a5f54(l, lid0, t180, x11, x14, x15, t0, x17);
							}
							x32 = t181;
							let t186 = splat(2147483647u32);
							x33 = R([vandq_u32(x21[0], t186[0])]);
							let t187 = i64463e228f406e83(l, lid0, t180, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x33, x17, x18);
							x34 = R([vcneq_u32(t187[0], t109[0])]);
							x35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t188 = splat(x18.wrapping_mul(8u32));
							let t189: R<1> = R([vaddq_u32(t188[0], x33[0])]);
							let t190: R<1>;
							let t191 = bits(&t180);
							if t191.count_ones() <= 2 {
								let t192 = core::mem::transmute::<R<1>, [u32; 16]>(t189);
								let mut t193 = [0u32; 16];
								let mut t194 = t191;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t192[j]);
									t193[j] = if t195 { u32::MAX } else { 0 };
								}
								t190 = core::mem::transmute::<[u32; 16], R<1>>(t193);
							} else {
								let t196 = splat64(x14 as usize as u64);
								t190 = i34384edc517d1117(l, lid0, t180, t196, t189);
							}
							let t197 = splat(if (t29.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
							let t198: R<1> = R([vandq_u32(t190[0], t197[0])]);
							let t199: R<1> = R([vandq_u32(t180[0], t198[0])]);
							if any(&t199) {
								x36 = i64463e228f406e83(l, lid0, t199, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
								let t200: R<1>;
								let t201 = bits(&t199);
								if t201.count_ones() <= 2 {
									let t202 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
									let mut t203 = [0u32; 16];
									let mut t204 = t201;
									while t204 != 0 {
										let j = t204.trailing_zeros() as usize;
										t204 &= t204 - 1;
										let t205 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t202[j]);
										t203[j] = t205;
									}
									t200 = core::mem::transmute::<[u32; 16], R<1>>(t203);
								} else {
									let t206 = splat64(x11 as usize as u64);
									t200 = i6b371e870e33c626(l, lid0, t199, t206, x19);
								}
								x37 = i3e55c1767a9e4508(l, lid0, t199, arg0, x14, x16, x36, t200, x32);
								let t207 = splat(4u32);
								let t208: R<1> = R([vmulq_u32(t207[0], x36[0])]);
								let t209 = splat(2u32);
								let t210: R<1> = R([vaddq_u32(t208[0], t209[0])]);
								let t211: R<1> = R([vmulq_u32(t207[0], t210[0])]);
								let t212 = splat(384u32);
								let t213: R<1> = R([vaddq_u32(t212[0], t211[0])]);
								let t214 = ix_on(t199, t213);
								let t215 = ld_u32(x16 as *const u8, t214, 1);
								let t216: R<1> = R([vsubq_u32(t109[0], t215[0])]);
								x38 = cat_w(lo(t216), Z1);
								let t217: R<1> = R([vceqq_u32(x37[0], t109[0])]);
								let t218: R<1> = R([vbicq_u32(t199[0], t217[0])]);
								let mut t219: R<1> = t217;
								if any(&t218) {
									let t220: R<1>;
									let t221 = bits(&t218);
									if t221.count_ones() <= 2 {
										let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let mut t223 = [0u32; 16];
										let mut t224 = t221;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t222[j], 2u32);
											t223[j] = t225;
										}
										t220 = core::mem::transmute::<[u32; 16], R<1>>(t223);
									} else {
										let t226 = splat64(x14 as usize as u64);
										t220 = i5fc9e3d704c246fd(l, lid0, t218, t226, x32, 2u32);
									}
									let t227: R<1>;
									let t228 = bits(&t218);
									if t228.count_ones() <= 2 {
										let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let mut t230 = [0u32; 16];
										let mut t231 = t228;
										while t231 != 0 {
											let j = t231.trailing_zeros() as usize;
											t231 &= t231 - 1;
											let t232 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t229[j], 1u32);
											t230[j] = t232;
										}
										t227 = core::mem::transmute::<[u32; 16], R<1>>(t230);
									} else {
										let t233 = splat64(x14 as usize as u64);
										t227 = i5fc9e3d704c246fd(l, lid0, t218, t233, x32, 1u32);
									}
									let t234 = splat(1u32);
									let t235: R<1> = R([vsubq_u32(t227[0], t234[0])]);
									let t236 = splat64(arg0 as usize as u64);
									let t237 = i35c2d45e0abb7129(l, lid0, t218, t236, t220, x37, t235);
									let t238 = lt64s(t237, x38);
									t219 = R([vbslq_u32(t218[0], t238[0], t219[0])]);
								}
								x35 = R([vbslq_u32(t199[0], t219[0], x35[0])]);
							}
							let t239: R<1> = R([vorrq_u32(x34[0], x35[0])]);
							let t240: R<1> = R([vandq_u32(t180[0], t239[0])]);
							{
								let t241: R<1>;
								let t242 = bits(&t240);
								if t242.count_ones() <= 2 {
									let mut t243 = [0u32; 16];
									let mut t244 = t242;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
										t243[j] = t245;
									}
									t241 = core::mem::transmute::<[u32; 16], R<1>>(t243);
								} else {
									let t246 = splat64(x15 as usize as u64);
									t241 = i5eb6b67aede8ef98(l, lid0, t240, t246, t0, t12);
								}
								let t247 = splat(1879048191u32);
								let t248 = words1(t241);
								stj_u32(t240, t247, |j| (x15 as *mut u8).add(t248[j] as usize * 1));
							}
						}
					}
				}
			}
		}
	}
}

/// `phase_bloom_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie61d2b13833c175d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t6, 48);
	x5 = i2e7ff3d92a83bab7(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 312);
	x6 = i385733f61a2e9b05(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 48);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 312);
	let mut t14x = [0u32; 16];
	let mut t14y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
	for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
	x7 = i2a816a15fb84a1c4(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	let t16 = splat64(0u64);
	let t17 = Z1;
	x8 = i4a2018214846db0e(l, lid0, live, t16, t17, x7);
	let t18 = ix_on(live, t5);
	let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 48);
	let t20: R<1> = R([vmulq_u32(x4[0], x6[0])]);
	let t21 = shr64(x7, 32u64 as u32);
	let t22: R<1> = R([t21[0]]);
	let t23 = splat(1u32);
	let t24: R<1> = R([vsubq_u32(x6[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t22[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(t20[0], t25[0])]);
	x9 = i76862d642ca070be(l, lid0, live, x1, t19, x6, t26);
	let t27: R<1> = R([x8[0]]);
	let t28 = id910e6ff58564cb1(l, lid0, live, x1, x9, t27);
	let t29 = shr64(x8, 32u64 as u32);
	let t30: R<1> = R([t29[0]]);
	let t31: R<1> = R([vcneq_u32(t30[0], t17[0])]);
	let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
	{
		let t33 = shr64(x8, 32u64 as u32);
		let t34: R<1> = R([t33[0]]);
		let t35 = id910e6ff58564cb1(l, lid0, t32, x1.wrapping_add(4u64 as usize), x9, t34);
	}
}

