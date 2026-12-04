//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaea30d12d24cc10(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z1; 26];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(264))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(264))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i42edcaf146fce5d0(l, lid0, live, x0b, x0i, x2);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = id2f18de6b064ed04(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t13 = [0u32; 16];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = i8617aed69e46bb67(l, lid0, live, x4, x2);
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
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i01db6121af90ccc3(l, lid0, live, x4, x2);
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
					let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t37 = [0u32; 16];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t33 = i2ff77367b1c1ed89(l, lid0, t31, x4, x7);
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
					let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t54 = [0u32; 16];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					t49 = i9aa1d53949db50ef(l, lid0, t48, x4, x2, x7);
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
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t67 = [0u32; 16];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
				} else {
					t63 = ie4743477d8f67540(l, lid0, live, x4, x5, 29u32);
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
						let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
						let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t79 = [0u32; 16];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
					} else {
						t75 = ie4743477d8f67540(l, lid0, live, x4, x2, 28u32);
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
							x9 = ife004d8ad31dc02c(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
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
							let t92 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t91, 264);
							let t93 = cat_w(lo(x2), Z1);
							let t94 = splat64(0i64 as u64);
							i62d8f00039284d42(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<1>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
								let mut t99 = [0u32; 16];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
							} else {
								t95 = ie4743477d8f67540(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102: R<1> = R([vcneq_u32(x10[0], t22[0])]);
							let t103: R<1> = R([vandq_u32(live[0], t102[0])]);
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = i632d353e9cd0c7f8(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
									let t106: R<1> = R([vcneq_u32(x11[0], t22[0])]);
									let t107: R<1> = R([vandq_u32(t104[0], t106[0])]);
									{
										res = R([vbslq_u32(t107[0], x11[0], res[0])]);
										live = R([vbicq_u32(live[0], t107[0])]);
									}
									t104 = R([vandq_u32(t104[0], live[0])]);
									if any(&t104) {
										let t108 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = R([vandq_u32(t104[0], t108[0])]);
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t109: R<1>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
									let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
									let mut t113 = [0u32; 16];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 16], R<1>>(t113);
								} else {
									t109 = ie4743477d8f67540(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t109;
								let t116: R<1> = R([vceqq_u32(x12[0], t22[0])]);
								let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
								{
									res = R([vbslq_u32(t117[0], t22[0], res[0])]);
									live = R([vbicq_u32(live[0], t117[0])]);
								}
								if any(&live) {
									let t118: R<1>;
									let t119 = bits(&live);
									if t119.count_ones() <= 2 {
										let t120 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
										let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
										let mut t122 = [0u32; 16];
										let mut t123 = t119;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t120[16 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = core::mem::transmute::<[u32; 16], R<1>>(t122);
									} else {
										t118 = i8617aed69e46bb67(l, lid0, live, x4, x12);
									}
									let t125 = splat(23u32);
									let t126: R<1> = R([vcneq_u32(t118[0], t125[0])]);
									let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
									if any(&t127) {
										let mut t128 = t127;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
											let t129 = splat(8u32);
											res = R([vbslq_u32(t128[0], t129[0], res[0])]);
											live = R([vbicq_u32(live[0], t128[0])]);
											t128 = R([vandq_u32(t128[0], live[0])]);
											if any(&t128) {
												let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t128 = R([vandq_u32(t128[0], t130[0])]);
											}
											if !any(&t128) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t131: R<1>;
										let t132 = bits(&live);
										if t132.count_ones() <= 2 {
											let t133 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
											let mut t135 = [0u32; 16];
											let mut t136 = t132;
											while t136 != 0 {
												let j = t136.trailing_zeros() as usize;
												t136 &= t136 - 1;
												let t137 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = core::mem::transmute::<[u32; 16], R<1>>(t135);
										} else {
											t131 = i01db6121af90ccc3(l, lid0, live, x4, x12);
										}
										x14 = t131;
										let mut t138 = live;
										loop {
											let t139: R<1> = R([vcneq_u32(x14[0], t22[0])]);
											t138 = R([vandq_u32(t138[0], t139[0])]);
											if !any(&t138) { break; }
											let mut t140 = Z1;
											let t141: R<1>;
											let t142 = bits(&t138);
											if t142.count_ones() <= 2 {
												let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t145 = [0u32; 16];
												let mut t146 = t142;
												while t146 != 0 {
													let j = t146.trailing_zeros() as usize;
													t146 &= t146 - 1;
													let t147 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = core::mem::transmute::<[u32; 16], R<1>>(t145);
											} else {
												t141 = i84ba200539be6069(l, lid0, t138, x4, x14);
											}
											let t148: R<1> = R([vmvnq_u32(t141[0])]);
											let t149: R<1> = R([vandq_u32(t138[0], t148[0])]);
											if any(&t149) {
												t140 = R([vorrq_u32(t140[0], t149[0])]);
											}
											let t150: R<1> = R([vbicq_u32(vandq_u32(t138[0], live[0]), t140[0])]);
											if any(&t150) {
												let t151: R<1>;
												let t152 = bits(&t150);
												if t152.count_ones() <= 2 {
													let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
													let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
													let mut t155 = [0u32; 16];
													let mut t156 = t152;
													while t156 != 0 {
														let j = t156.trailing_zeros() as usize;
														t156 &= t156 - 1;
														let t157 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = core::mem::transmute::<[u32; 16], R<1>>(t155);
												} else {
													t151 = i8617aed69e46bb67(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159: R<1> = R([vceqq_u32(x15[0], t158[0])]);
												let t160: R<1> = R([vandq_u32(t150[0], t159[0])]);
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t162, 264);
														x16 = i4c724957f21e3121(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
														let t164: R<1> = R([vcneq_u32(x16[0], t22[0])]);
														let t165: R<1> = R([vandq_u32(t161[0], t164[0])]);
														{
															res = R([vbslq_u32(t165[0], x16[0], res[0])]);
															live = R([vbicq_u32(live[0], t165[0])]);
														}
														t161 = R([vandq_u32(t161[0], live[0])]);
														if any(&t161) {
															let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t161 = R([vandq_u32(t161[0], t166[0])]);
														}
														if !any(&t161) { break; }
													}
												}
												let t167: R<1> = R([vbicq_u32(t150[0], t159[0])]);
												if any(&t167) {
													let t168 = splat(26u32);
													let t169: R<1> = R([vceqq_u32(x15[0], t168[0])]);
													let t170: R<1> = R([vandq_u32(t167[0], t169[0])]);
													if any(&t170) {
														let t171: R<1>;
														let t172 = bits(&t170);
														if t172.count_ones() <= 2 {
															let t173 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
															let mut t175 = [0u32; 16];
															let mut t176 = t172;
															while t176 != 0 {
																let j = t176.trailing_zeros() as usize;
																t176 &= t176 - 1;
																let t177 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t173[16 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = core::mem::transmute::<[u32; 16], R<1>>(t175);
														} else {
															t171 = ie4743477d8f67540(l, lid0, t170, x4, x14, 33u32);
														}
														x17 = t171;
														let t178: R<1> = R([vceqq_u32(x17[0], t22[0])]);
														let t179: R<1> = R([vandq_u32(t170[0], t178[0])]);
														if any(&t179) {
															let mut t180 = t179;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t180[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t181 = splat(9u32);
																res = R([vbslq_u32(t180[0], t181[0], res[0])]);
																live = R([vbicq_u32(live[0], t180[0])]);
																t180 = R([vandq_u32(t180[0], live[0])]);
																if any(&t180) {
																	let t182 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t180 = R([vandq_u32(t180[0], t182[0])]);
																}
																if !any(&t180) { break; }
															}
														}
														let t183: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t140[0])]);
														if any(&t183) {
															let t184: R<1>;
															let t185 = bits(&t183);
															if t185.count_ones() <= 2 {
																let t186 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
																let mut t188 = [0u32; 16];
																let mut t189 = t185;
																while t189 != 0 {
																	let j = t189.trailing_zeros() as usize;
																	t189 &= t189 - 1;
																	let t190 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t186[16 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = core::mem::transmute::<[u32; 16], R<1>>(t188);
															} else {
																t184 = i8617aed69e46bb67(l, lid0, t183, x4, x17);
															}
															let t191: R<1> = R([vcneq_u32(t184[0], t158[0])]);
															let t192: R<1> = R([vandq_u32(t183[0], t191[0])]);
															if any(&t192) {
																let mut t193 = t192;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t193[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t194 = splat(10u32);
																	res = R([vbslq_u32(t193[0], t194[0], res[0])]);
																	live = R([vbicq_u32(live[0], t193[0])]);
																	t193 = R([vandq_u32(t193[0], live[0])]);
																	if any(&t193) {
																		let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t193 = R([vandq_u32(t193[0], t195[0])]);
																	}
																	if !any(&t193) { break; }
																}
															}
															let t196: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t140[0])]);
															if any(&t196) {
																let mut t197 = t196;
																loop {
																	let t198 = ix_on(t197, t0);
																	let t199 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t198, 264);
																	x18 = i4c724957f21e3121(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
																	let t200: R<1> = R([vcneq_u32(x18[0], t22[0])]);
																	let t201: R<1> = R([vandq_u32(t197[0], t200[0])]);
																	{
																		res = R([vbslq_u32(t201[0], x18[0], res[0])]);
																		live = R([vbicq_u32(live[0], t201[0])]);
																	}
																	t197 = R([vandq_u32(t197[0], live[0])]);
																	if any(&t197) {
																		let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t197 = R([vandq_u32(t197[0], t202[0])]);
																	}
																	if !any(&t197) { break; }
																}
															}
														}
													}
													let t203: R<1> = R([vbicq_u32(t167[0], t169[0])]);
													if any(&t203) {
														let t204 = splat(27u32);
														let t205: R<1> = R([vceqq_u32(x15[0], t204[0])]);
														let t206: R<1> = R([vandq_u32(t203[0], t205[0])]);
														if any(&t206) {
															let t207: R<1>;
															let t208 = bits(&t206);
															if t208.count_ones() <= 2 {
																let t209 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																let t210 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																let mut t211 = [0u32; 16];
																let mut t212 = t208;
																while t212 != 0 {
																	let j = t212.trailing_zeros() as usize;
																	t212 &= t212 - 1;
																	let t213 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = core::mem::transmute::<[u32; 16], R<1>>(t211);
															} else {
																t207 = ie4743477d8f67540(l, lid0, t206, x4, x14, 35u32);
															}
															x19 = t207;
															let t214: R<1> = R([vceqq_u32(x19[0], t22[0])]);
															let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
															if any(&t215) {
																let mut t216 = t215;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t216[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t217 = splat(11u32);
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
															let t219: R<1> = R([vbicq_u32(vandq_u32(t206[0], live[0]), t140[0])]);
															if any(&t219) {
																let t220: R<1>;
																let t221 = bits(&t219);
																if t221.count_ones() <= 2 {
																	let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																	let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																	let mut t224 = [0u32; 16];
																	let mut t225 = t221;
																	while t225 != 0 {
																		let j = t225.trailing_zeros() as usize;
																		t225 &= t225 - 1;
																		let t226 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t222[16 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
																} else {
																	t220 = ie4743477d8f67540(l, lid0, t219, x4, x14, 36u32);
																}
																x20 = t220;
																let t227: R<1> = R([vceqq_u32(x20[0], t22[0])]);
																let mut t228 = Z1;
																let t229: R<1> = R([vandq_u32(t219[0], t227[0])]);
																let t230: R<1> = R([vbicq_u32(t219[0], t227[0])]);
																{
																	t228 = R([vbslq_u32(t229[0], t23[0], t228[0])]);
																}
																if any(&t230) {
																	let t231: R<1>;
																	let t232 = bits(&t230);
																	if t232.count_ones() <= 2 {
																		let t233 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																		let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																		let mut t235 = [0u32; 16];
																		let mut t236 = t232;
																		while t236 != 0 {
																			let j = t236.trailing_zeros() as usize;
																			t236 &= t236 - 1;
																			let t237 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = core::mem::transmute::<[u32; 16], R<1>>(t235);
																	} else {
																		t231 = i8617aed69e46bb67(l, lid0, t230, x4, x20);
																	}
																	t228 = R([vbslq_u32(t230[0], t231[0], t228[0])]);
																}
																x21 = t228;
																let t238 = splat(31u32);
																let t239: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																let t240 = splat(32u32);
																let t241: R<1> = R([vceqq_u32(x21[0], t240[0])]);
																let t242: R<1> = R([vorrq_u32(t239[0], t241[0])]);
																let t243: R<1> = R([vandq_u32(t219[0], t242[0])]);
																let mut t244: R<1> = t242;
																if any(&t243) {
																	let t245: R<2>;
																	let t246 = bits(&t243);
																	if t246.count_ones() <= 2 {
																		let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																		let mut t248 = [0u32; 32];
																		let mut t249 = t246;
																		while t249 != 0 {
																			let j = t249.trailing_zeros() as usize;
																			t249 &= t249 - 1;
																			let t250 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[16 + j] = (t251 >> 32) as u32;
																		}
																		t245 = core::mem::transmute::<[u32; 32], R<2>>(t248);
																	} else {
																		let t252: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(264))]);
																		let t253: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(264))]);
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i2e36442fbb214c05(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t257, 264);
																	let t259 = eq64(t245, t258);
																	t244 = R([vbslq_u32(t243[0], t259[0], t244[0])]);
																}
																let t260: R<1> = R([vandq_u32(t219[0], t244[0])]);
																if any(&t260) {
																	let t261: R<1>;
																	let t262 = bits(&t260);
																	if t262.count_ones() <= 2 {
																		let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																		let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																		let mut t265 = [0u32; 16];
																		let mut t266 = t262;
																		while t266 != 0 {
																			let j = t266.trailing_zeros() as usize;
																			t266 &= t266 - 1;
																			let t267 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
																	} else {
																		t261 = ie4743477d8f67540(l, lid0, t260, x4, x14, 34u32);
																	}
																	x22 = t261;
																	let t268: R<1> = R([vceqq_u32(x22[0], t22[0])]);
																	let t269: R<1> = R([vandq_u32(t260[0], t268[0])]);
																	if any(&t269) {
																		let mut t270 = t269;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t270[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																			let t271 = splat(12u32);
																			res = R([vbslq_u32(t270[0], t271[0], res[0])]);
																			live = R([vbicq_u32(live[0], t270[0])]);
																			t270 = R([vandq_u32(t270[0], live[0])]);
																			if any(&t270) {
																				let t272 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t270 = R([vandq_u32(t270[0], t272[0])]);
																			}
																			if !any(&t270) { break; }
																		}
																	}
																	let t273: R<1> = R([vbicq_u32(vandq_u32(t260[0], live[0]), t140[0])]);
																	if any(&t273) {
																		let t274: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																		let t275: R<1> = R([vandq_u32(t273[0], t274[0])]);
																		if any(&t275) {
																			let t276: R<1>;
																			let t277 = bits(&t275);
																			if t277.count_ones() <= 2 {
																				let t278 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																				let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																				let mut t280 = [0u32; 16];
																				let mut t281 = t277;
																				while t281 != 0 {
																					let j = t281.trailing_zeros() as usize;
																					t281 &= t281 - 1;
																					let t282 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
																			} else {
																				t276 = ie4743477d8f67540(l, lid0, t275, x4, x20, 39u32);
																			}
																			x23 = t276;
																			let t283: R<1> = R([vceqq_u32(x23[0], t22[0])]);
																			let t284: R<1> = R([vandq_u32(t275[0], t283[0])]);
																			if any(&t284) {
																				let mut t285 = t284;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t285[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t286 = splat(16u32);
																					res = R([vbslq_u32(t285[0], t286[0], res[0])]);
																					live = R([vbicq_u32(live[0], t285[0])]);
																					t285 = R([vandq_u32(t285[0], live[0])]);
																					if any(&t285) {
																						let t287 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t285 = R([vandq_u32(t285[0], t287[0])]);
																					}
																					if !any(&t285) { break; }
																				}
																			}
																			let t288: R<1> = R([vbicq_u32(vandq_u32(t275[0], live[0]), t140[0])]);
																			if any(&t288) {
																				let t289 = ix_on(t288, t0);
																				let t290 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t289, 264);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t292, 264);
																				let t294: R<2>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
																					let mut t297 = [0u32; 32];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[16 + j] = (t300 >> 32) as u32;
																					}
																					t294 = core::mem::transmute::<[u32; 32], R<2>>(t297);
																				} else {
																					let t301: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(264))]);
																					let t302: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(264))]);
																					let t303 = cat_w(lo(t301), lo(t302));
																					let t304 = splat64(x0b as usize as u64) + t303;
																					let t305 = cat_w(lo(t304), hi(t304));
																					t294 = i2e36442fbb214c05(l, lid0, t288, t305, x23);
																				}
																				let t306 = cat_w(lo(x2), Z1);
																				let t307 = splat64(((-1i32) as i64) as u64);
																				i62d8f00039284d42(l, lid0, t288, x1b, x1i, 1u32, t290, t306, t291, t307, t293, t294);
																				let t308: R<1>;
																				let t309 = bits(&t288);
																				if t309.count_ones() <= 2 {
																					let t310 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																					let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																					let mut t312 = [0u32; 16];
																					let mut t313 = t309;
																					while t313 != 0 {
																						let j = t313.trailing_zeros() as usize;
																						t313 &= t313 - 1;
																						let t314 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t310[16 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = core::mem::transmute::<[u32; 16], R<1>>(t312);
																				} else {
																					t308 = ie4743477d8f67540(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315: R<1> = R([vcneq_u32(x24[0], t22[0])]);
																				let t316: R<1> = R([vandq_u32(t288[0], t315[0])]);
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = i632d353e9cd0c7f8(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t318: R<1> = R([vcneq_u32(x25[0], t22[0])]);
																						let t319: R<1> = R([vandq_u32(t317[0], t318[0])]);
																						{
																							res = R([vbslq_u32(t319[0], x25[0], res[0])]);
																							live = R([vbicq_u32(live[0], t319[0])]);
																						}
																						t317 = R([vandq_u32(t317[0], live[0])]);
																						if any(&t317) {
																							let t320 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t317 = R([vandq_u32(t317[0], t320[0])]);
																						}
																						if !any(&t317) { break; }
																					}
																				}
																			}
																		}
																		let t321: R<1> = R([vbicq_u32(t273[0], t274[0])]);
																		if any(&t321) {
																			let t322: R<1>;
																			let t323 = bits(&t321);
																			if t323.count_ones() <= 2 {
																				let t324 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																				let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																				let mut t326 = [0u32; 16];
																				let mut t327 = t323;
																				while t327 != 0 {
																					let j = t327.trailing_zeros() as usize;
																					t327 &= t327 - 1;
																					let t328 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t324[16 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = core::mem::transmute::<[u32; 16], R<1>>(t326);
																			} else {
																				t322 = ie4743477d8f67540(l, lid0, t321, x4, x20, 35u32);
																			}
																			x26 = t322;
																			let t329: R<1> = R([vceqq_u32(x26[0], t22[0])]);
																			let t330: R<1> = R([vandq_u32(t321[0], t329[0])]);
																			if any(&t330) {
																				let mut t331 = t330;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t331[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t332 = splat(17u32);
																					res = R([vbslq_u32(t331[0], t332[0], res[0])]);
																					live = R([vbicq_u32(live[0], t331[0])]);
																					t331 = R([vandq_u32(t331[0], live[0])]);
																					if any(&t331) {
																						let t333 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t331 = R([vandq_u32(t331[0], t333[0])]);
																					}
																					if !any(&t331) { break; }
																				}
																			}
																			let t334: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t140[0])]);
																			if any(&t334) {
																				let t335 = ix_on(t334, t0);
																				let t336 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t335, 264);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t338, 264);
																				let t340: R<2>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
																					let mut t343 = [0u32; 32];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[16 + j] = (t346 >> 32) as u32;
																					}
																					t340 = core::mem::transmute::<[u32; 32], R<2>>(t343);
																				} else {
																					let t347: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(264))]);
																					let t348: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(264))]);
																					let t349 = cat_w(lo(t347), lo(t348));
																					let t350 = splat64(x0b as usize as u64) + t349;
																					let t351 = cat_w(lo(t350), hi(t350));
																					t340 = i2e36442fbb214c05(l, lid0, t334, t351, x26);
																				}
																				let t352 = cat_w(lo(x2), Z1);
																				let t353 = splat64(((-1i32) as i64) as u64);
																				i62d8f00039284d42(l, lid0, t334, x1b, x1i, 1u32, t336, t352, t337, t353, t339, t340);
																				x27 = 0u32;
																				let mut t354 = t334;
																				loop {
																					let t355 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t354 = R([vandq_u32(t354[0], t355[0])]);
																					if !any(&t354) { break; }
																					let t356: u32;
																					if ((x27) == (0u32)) {
																						t356 = 34u32;
																					} else {
																						t356 = 36u32;
																					}
																					let t357: R<1>;
																					let t358 = bits(&t354);
																					if t358.count_ones() <= 2 {
																						let t359 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																						let t360 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
																						let mut t361 = [0u32; 16];
																						let mut t362 = t358;
																						while t362 != 0 {
																							let j = t362.trailing_zeros() as usize;
																							t362 &= t362 - 1;
																							let t363 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t359[16 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = core::mem::transmute::<[u32; 16], R<1>>(t361);
																					} else {
																						t357 = ie4743477d8f67540(l, lid0, t354, x4, x20, t356);
																					}
																					x28 = t357;
																					let t364: R<1> = R([vceqq_u32(x28[0], t22[0])]);
																					let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
																					if any(&t365) {
																						let mut t366 = t365;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t366[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																							let t367 = splat(18u32);
																							res = R([vbslq_u32(t366[0], t367[0], res[0])]);
																							live = R([vbicq_u32(live[0], t366[0])]);
																							t366 = R([vandq_u32(t366[0], live[0])]);
																							if any(&t366) {
																								let t368 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t366 = R([vandq_u32(t366[0], t368[0])]);
																							}
																							if !any(&t366) { break; }
																						}
																					}
																					let t369: R<1> = R([vandq_u32(t354[0], live[0])]);
																					if any(&t369) {
																						let t370 = ix_on(t369, t0);
																						let t371 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t370, 264);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z1);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z1);
																						i62d8f00039284d42(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = i1b84fa61e797713f(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
																							let t378: R<1> = R([vcneq_u32(x29[0], t22[0])]);
																							let t379: R<1> = R([vandq_u32(t377[0], t378[0])]);
																							{
																								res = R([vbslq_u32(t379[0], x29[0], res[0])]);
																								live = R([vbicq_u32(live[0], t379[0])]);
																							}
																							t377 = R([vandq_u32(t377[0], live[0])]);
																							if any(&t377) {
																								let t380 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t377 = R([vandq_u32(t377[0], t380[0])]);
																							}
																							if !any(&t377) { break; }
																						}
																					}
																					let t381: R<1> = R([vandq_u32(t354[0], live[0])]);
																					let t382 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t354 = R([vandq_u32(t354[0], live[0])]);
																				}
																			}
																		}
																		let t383: R<1> = R([vbicq_u32(vandq_u32(t273[0], live[0]), t140[0])]);
																		if any(&t383) {
																			let t384 = ix_on(t383, t0);
																			let t385 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t384, 264);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z1);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z1);
																			i62d8f00039284d42(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = i1b84fa61e797713f(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
																				let t392: R<1> = R([vcneq_u32(x30[0], t22[0])]);
																				let t393: R<1> = R([vandq_u32(t391[0], t392[0])]);
																				{
																					res = R([vbslq_u32(t393[0], x30[0], res[0])]);
																					live = R([vbicq_u32(live[0], t393[0])]);
																				}
																				t391 = R([vandq_u32(t391[0], live[0])]);
																				if any(&t391) {
																					let t394 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t391 = R([vandq_u32(t391[0], t394[0])]);
																				}
																				if !any(&t391) { break; }
																			}
																			let t395: R<1> = R([vbicq_u32(vandq_u32(t383[0], live[0]), t140[0])]);
																			if any(&t395) {
																				let t396 = x13;
																				x13 = R([vsubq_u32(x13[0], t395[0])]);
																				t140 = R([vorrq_u32(t140[0], t395[0])]);
																			}
																		}
																	}
																}
																let t397: R<1> = R([vbicq_u32(vandq_u32(t219[0], live[0]), t140[0])]);
																if any(&t397) {
																	let t398 = ix_on(t397, t0);
																	let t399 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t398, 264);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t401, 264);
																	let t403: R<2>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																		let mut t406 = [0u32; 32];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[16 + j] = (t409 >> 32) as u32;
																		}
																		t403 = core::mem::transmute::<[u32; 32], R<2>>(t406);
																	} else {
																		let t410: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(264))]);
																		let t411: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(264))]);
																		let t412 = cat_w(lo(t410), lo(t411));
																		let t413 = splat64(x0b as usize as u64) + t412;
																		let t414 = cat_w(lo(t413), hi(t413));
																		t403 = i2e36442fbb214c05(l, lid0, t397, t414, x19);
																	}
																	let t415 = cat_w(lo(x2), Z1);
																	let t416 = splat64(((-1i32) as i64) as u64);
																	i62d8f00039284d42(l, lid0, t397, x1b, x1i, 1u32, t399, t415, t400, t416, t402, t403);
																	x31 = 0u32;
																	let mut t417 = t397;
																	loop {
																		let t418 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t417 = R([vandq_u32(t417[0], t418[0])]);
																		if !any(&t417) { break; }
																		let t419: u32;
																		if ((x31) == (0u32)) {
																			t419 = 34u32;
																		} else {
																			t419 = 36u32;
																		}
																		let t420: R<1>;
																		let t421 = bits(&t417);
																		if t421.count_ones() <= 2 {
																			let t422 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																			let t423 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																			let mut t424 = [0u32; 16];
																			let mut t425 = t421;
																			while t425 != 0 {
																				let j = t425.trailing_zeros() as usize;
																				t425 &= t425 - 1;
																				let t426 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t422[16 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = core::mem::transmute::<[u32; 16], R<1>>(t424);
																		} else {
																			t420 = ie4743477d8f67540(l, lid0, t417, x4, x14, t419);
																		}
																		x32 = t420;
																		let t427: R<1> = R([vceqq_u32(x32[0], t22[0])]);
																		let t428: R<1> = R([vandq_u32(t417[0], t427[0])]);
																		if any(&t428) {
																			let mut t429 = t428;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t429[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																				let t430 = splat(12u32);
																				res = R([vbslq_u32(t429[0], t430[0], res[0])]);
																				live = R([vbicq_u32(live[0], t429[0])]);
																				t429 = R([vandq_u32(t429[0], live[0])]);
																				if any(&t429) {
																					let t431 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t429 = R([vandq_u32(t429[0], t431[0])]);
																				}
																				if !any(&t429) { break; }
																			}
																		}
																		let t432: R<1> = R([vandq_u32(t417[0], live[0])]);
																		if any(&t432) {
																			let t433 = ix_on(t432, t0);
																			let t434 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t433, 264);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z1);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z1);
																			i62d8f00039284d42(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = i1b84fa61e797713f(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
																				let t441: R<1> = R([vcneq_u32(x33[0], t22[0])]);
																				let t442: R<1> = R([vandq_u32(t440[0], t441[0])]);
																				{
																					res = R([vbslq_u32(t442[0], x33[0], res[0])]);
																					live = R([vbicq_u32(live[0], t442[0])]);
																				}
																				t440 = R([vandq_u32(t440[0], live[0])]);
																				if any(&t440) {
																					let t443 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t440 = R([vandq_u32(t440[0], t443[0])]);
																				}
																				if !any(&t440) { break; }
																			}
																		}
																		let t444: R<1> = R([vandq_u32(t417[0], live[0])]);
																		let t445 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t417 = R([vandq_u32(t417[0], live[0])]);
																	}
																}
															}
														}
														let t446: R<1> = R([vbicq_u32(t203[0], t205[0])]);
														if any(&t446) {
															let mut t447 = t446;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t447[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t448 = splat(13u32);
																res = R([vbslq_u32(t447[0], t448[0], res[0])]);
																live = R([vbicq_u32(live[0], t447[0])]);
																t447 = R([vandq_u32(t447[0], live[0])]);
																if any(&t447) {
																	let t449 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t447 = R([vandq_u32(t447[0], t449[0])]);
																}
																if !any(&t447) { break; }
															}
														}
													}
												}
												let t450: R<1> = R([vbicq_u32(vandq_u32(t150[0], live[0]), t140[0])]);
												if any(&t450) {
													let t451 = x13;
													x13 = R([vsubq_u32(x13[0], t450[0])]);
												}
											}
											let t452: R<1> = R([vandq_u32(t138[0], live[0])]);
											let t453: R<1>;
											let t454 = bits(&t452);
											if t454.count_ones() <= 2 {
												let t455 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t456 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
												let t457 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t458 = [0u32; 16];
												let mut t459 = t454;
												while t459 != 0 {
													let j = t459.trailing_zeros() as usize;
													t459 &= t459 - 1;
													let t460 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t455[16 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = core::mem::transmute::<[u32; 16], R<1>>(t458);
											} else {
												t453 = i9aa1d53949db50ef(l, lid0, t452, x4, x12, x14);
											}
											x14 = R([vbslq_u32(t452[0], t453[0], x14[0])]);
											t138 = R([vandq_u32(t138[0], live[0])]);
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

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf06ca677bdc6b1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [[u8; 168]; 16] {
	let mut x7 = [[0u8; 168]; 16];
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	let t8 = ix_on(live, t1);
	let t9 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 168);
	let t10: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(168))]);
	let t11: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(168))]);
	let t12 = cat_w(lo(t10), lo(t11));
	let t13 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as usize as u64) + t12;
	let t14 = cat_w(lo(t13), hi(t13));
	ifbc44c644352c743(l, lid0, live, t9, x4, t14);
	for j in 0..16 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `wave_retract_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1a8b86649e58bf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i95883d5f5c3defea(l, lid0, live, t0);
	return res;
}

/// `wv_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab1fccd90e13eae9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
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
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t9 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i08dcee911c38a728(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 112);
		let t14: R<1>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], 1u32);
				t18[j] = t20;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			t14 = i5fc9e3d704c246fd(l, lid0, t10, t13, x2, 1u32);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(t14[0], t21[0])]);
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t23, 112);
		let t25: R<1> = R([t24[0]]);
		let t26 = cat_w(t25, Z1) + splat64(1i64 as u64);
		let t27 = bits(&t10);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				ic9eeecf195fa2d54(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64);
			}
		} else {
			i9b0579a3244d8e7c(l, lid0, t10, x1, t22, t26);
		}
	}
}

/// `st_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab2b78b9b400bc01(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_runs_shape_like`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab393d33c61eec29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `wave_retract_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5889ed5bddec01(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `item_digest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba90d04af78173e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = ib63875a79549801d(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t4);
			let mut t9 = [0u32; 32];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t7[16 + j] as u64) << 32 | t7[j] as u64, (t8[16 + j] as u64) << 32 | t8[j] as u64);
				let t12: u64 = t11;
				t9[j] = t12 as u32;
				t9[16 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			let t13 = splat64(0u64);
			t5 = i9746db4fcee249a6(l, lid0, t0, t13, 0u32, x2, t4);
		}
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t5[r], x2[r])));
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t15 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t16 = splat64(0u64);
	let t17 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t16, 0u32, x2, t17);
	return res;
}

