//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i618283889551afbb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z1; 26];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = ide5a7a02dc1eb240(l, lid0, live, x0b, x0i, x2);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i1eef11e36e8fe60a(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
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
				let t15 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = i35bdedd5006cfd63(l, lid0, live, x4, x2);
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
					let t30 = id95bbf101a5f5786(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i270dee02b6e87822(l, lid0, live, x4, x2);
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
						let t39 = i189c520515c550b7(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t33 = ia45a258e9a0bef35(l, lid0, t31, x4, x7);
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
						let t56 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					t49 = i4cd3f952feb2586f(l, lid0, t48, x4, x2, x7);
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
						let t69 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
				} else {
					t63 = i407712e04a9c783a(l, lid0, live, x4, x5, 29u32);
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
							let t81 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
					} else {
						t75 = i407712e04a9c783a(l, lid0, live, x4, x2, 28u32);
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
							x9 = i6194ff9173253194(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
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
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 272);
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
									let t101 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = core::mem::transmute::<[u32; 16], R<1>>(t99);
							} else {
								t95 = i407712e04a9c783a(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102: R<1> = R([vcneq_u32(x10[0], t22[0])]);
							let t103: R<1> = R([vandq_u32(live[0], t102[0])]);
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = ifc8f7a17f1dd0e57(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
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
										let t115 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 16], R<1>>(t113);
								} else {
									t109 = i407712e04a9c783a(l, lid0, live, x4, x2, 27u32);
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
											let t124 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t120[16 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = core::mem::transmute::<[u32; 16], R<1>>(t122);
									} else {
										t118 = i35bdedd5006cfd63(l, lid0, live, x4, x12);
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
												let t137 = id95bbf101a5f5786(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = core::mem::transmute::<[u32; 16], R<1>>(t135);
										} else {
											t131 = i270dee02b6e87822(l, lid0, live, x4, x12);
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
													let t147 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = core::mem::transmute::<[u32; 16], R<1>>(t145);
											} else {
												t141 = i51349644ca46459e(l, lid0, t138, x4, x14);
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
														let t157 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = core::mem::transmute::<[u32; 16], R<1>>(t155);
												} else {
													t151 = i35bdedd5006cfd63(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159: R<1> = R([vceqq_u32(x15[0], t158[0])]);
												let t160: R<1> = R([vandq_u32(t150[0], t159[0])]);
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t162, 272);
														x16 = i7ad39434fc4742ea(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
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
																let t177 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t173[16 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = core::mem::transmute::<[u32; 16], R<1>>(t175);
														} else {
															t171 = i407712e04a9c783a(l, lid0, t170, x4, x14, 33u32);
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
																	let t190 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t186[16 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = core::mem::transmute::<[u32; 16], R<1>>(t188);
															} else {
																t184 = i35bdedd5006cfd63(l, lid0, t183, x4, x17);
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
																	let t199 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t198, 272);
																	x18 = i7ad39434fc4742ea(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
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
																	let t213 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = core::mem::transmute::<[u32; 16], R<1>>(t211);
															} else {
																t207 = i407712e04a9c783a(l, lid0, t206, x4, x14, 35u32);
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
																		let t226 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t222[16 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
																} else {
																	t220 = i407712e04a9c783a(l, lid0, t219, x4, x14, 36u32);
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
																			let t237 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), ((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = core::mem::transmute::<[u32; 16], R<1>>(t235);
																	} else {
																		t231 = i35bdedd5006cfd63(l, lid0, t230, x4, x20);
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
																			let t250 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[16 + j] = (t251 >> 32) as u32;
																		}
																		t245 = core::mem::transmute::<[u32; 32], R<2>>(t248);
																	} else {
																		let t252: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																		let t253: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i2e36442fbb214c05(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t257, 272);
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
																			let t267 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
																	} else {
																		t261 = i407712e04a9c783a(l, lid0, t260, x4, x14, 34u32);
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
																					let t282 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
																			} else {
																				t276 = i407712e04a9c783a(l, lid0, t275, x4, x20, 39u32);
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
																				let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 272);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t292, 272);
																				let t294: R<2>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
																					let mut t297 = [0u32; 32];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[16 + j] = (t300 >> 32) as u32;
																					}
																					t294 = core::mem::transmute::<[u32; 32], R<2>>(t297);
																				} else {
																					let t301: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																					let t302: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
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
																						let t314 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t310[16 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = core::mem::transmute::<[u32; 16], R<1>>(t312);
																				} else {
																					t308 = i407712e04a9c783a(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315: R<1> = R([vcneq_u32(x24[0], t22[0])]);
																				let t316: R<1> = R([vandq_u32(t288[0], t315[0])]);
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = ifc8f7a17f1dd0e57(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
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
																					let t328 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t324[16 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = core::mem::transmute::<[u32; 16], R<1>>(t326);
																			} else {
																				t322 = i407712e04a9c783a(l, lid0, t321, x4, x20, 35u32);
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
																				let t336 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t335, 272);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t338, 272);
																				let t340: R<2>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
																					let mut t343 = [0u32; 32];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[16 + j] = (t346 >> 32) as u32;
																					}
																					t340 = core::mem::transmute::<[u32; 32], R<2>>(t343);
																				} else {
																					let t347: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																					let t348: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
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
																							let t363 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t359[16 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = core::mem::transmute::<[u32; 16], R<1>>(t361);
																					} else {
																						t357 = i407712e04a9c783a(l, lid0, t354, x4, x20, t356);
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
																						let t371 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t370, 272);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z1);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z1);
																						i62d8f00039284d42(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = ie090ae71b0e6ae40(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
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
																			let t385 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t384, 272);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z1);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z1);
																			i62d8f00039284d42(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = ie090ae71b0e6ae40(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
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
																	let t399 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t398, 272);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t401, 272);
																	let t403: R<2>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																		let mut t406 = [0u32; 32];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[16 + j] = (t409 >> 32) as u32;
																		}
																		t403 = core::mem::transmute::<[u32; 32], R<2>>(t406);
																	} else {
																		let t410: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
																		let t411: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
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
																				let t426 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), ((t422[16 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = core::mem::transmute::<[u32; 16], R<1>>(t424);
																		} else {
																			t420 = i407712e04a9c783a(l, lid0, t417, x4, x14, t419);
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
																			let t434 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t433, 272);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z1);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z1);
																			i62d8f00039284d42(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = ie090ae71b0e6ae40(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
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
													let t460 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t455[16 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = core::mem::transmute::<[u32; 16], R<1>>(t458);
											} else {
												t453 = i4cd3f952feb2586f(l, lid0, t452, x4, x12, x14);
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

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6194ff9173253194(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i407712e04a9c783a(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
			let t20: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i2e36442fbb214c05(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_given`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6197956b9ed3bef0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x3 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<1>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i5eb6b67aede8ef98(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29 = Z1;
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = splat(4u32);
		let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
		let t33 = splat(480u32);
		let t34: R<1> = R([vaddq_u32(t33[0], t32[0])]);
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37: R<1> = R([vcneq_u32(t36[0], x3[0])]);
		t9 = R([vbslq_u32(t8[0], t37[0], t9[0])]);
	}
	let t38: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t39: R<1> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<1>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t50 = [0u32; 16];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i5eb6b67aede8ef98(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, t38);
		let t57: R<1>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let mut t60 = [0u32; 16];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i4c9f68d4e8f2f1b4(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
		} else {
			t57 = i60acfd07f4a47df5(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64: R<1> = R([vmvnq_u32(t57[0])]);
		t39 = R([vbslq_u32(t38[0], t64[0], t39[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t65[0], t66[0], res[0])]);
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t73 = [0u32; 16];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t69 = i5fc9e3d704c246fd(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<1>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(t81);
			let mut t86 = [0u32; 16];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t84[16 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = core::mem::transmute::<[u32; 16], R<1>>(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i5eb6b67aede8ef98(l, lid0, live, t79, t81, t89);
		}
		let t90: R<1> = R([t82[0]]);
		let t91 = t77 + cat_w(t90, Z1);
		x5 = lda_u32(t91, live);
		let t92: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t93[0], t94[0], res[0])]);
			live = R([vbicq_u32(live[0], t93[0])]);
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<1>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
					let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t102 = [0u32; 16];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t100[16 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 16], R<1>>(t102);
				} else {
					t98 = i6b371e870e33c626(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106: R<1> = R([vcltq_u32(t105[0], t98[0])]);
				t95 = R([vandq_u32(t95[0], t106[0])]);
				if !any(&t95) { break; }
				let t107: R<1>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t110 = [0u32; 16];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
				} else {
					let t113 = splat(x6);
					t107 = i76407ef7fb0397e1(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<1> = R([x7[0]]);
				let t117 = t115 + cat_w(t116, Z1);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119: R<1> = R([vceqq_u32(x8[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(t95[0], t119[0])]);
				let mut t121: R<1> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i99fb903720552569(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(x7[0], t134[0])]);
					let t136: R<1> = R([t135[0]]);
					let t137 = t133 + cat_w(t136, Z1);
					let t138 = lda_u32(t137, t120);
					let t139: R<1> = R([vshlq_u32(t138[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
					let t140 = splat(255u32);
					let t141: R<1> = R([vandq_u32(t139[0], t140[0])]);
					let t142 = i99fb903720552569(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = R([vbslq_u32(t120[0], t143[0], t121[0])]);
				}
				let t144: R<1> = R([vandq_u32(t95[0], t121[0])]);
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t144[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				let t146: R<1> = R([vandq_u32(t95[0], live[0])]);
				if any(&t146) {
					let t147 = splat(4u32);
					let t148: R<1> = R([vceqq_u32(x8[0], t147[0])]);
					let t149 = splat(5u32);
					let t150: R<1> = R([vceqq_u32(x8[0], t149[0])]);
					let t151: R<1> = R([vorrq_u32(t148[0], t150[0])]);
					let t152: R<1> = R([vandq_u32(t146[0], t151[0])]);
					let mut t153: R<1> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i99fb903720552569(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<2>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 32]>(t161);
							let t165 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t166 = [0u32; 32];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t164[16 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[16 + j] = (t169 >> 32) as u32;
							}
							t162 = core::mem::transmute::<[u32; 32], R<2>>(t166);
						} else {
							t162 = i6b87902b078cd66c(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = R([vbslq_u32(t152[0], t170[0], t153[0])]);
					}
					let t171: R<1> = R([vandq_u32(t146[0], t153[0])]);
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t171[0], t172[0], res[0])]);
						live = R([vbicq_u32(live[0], t171[0])]);
					}
				}
				let t173: R<1> = R([vandq_u32(t95[0], live[0])]);
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = R([vandq_u32(t95[0], live[0])]);
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t175[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61a0e71d612ff442(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61e9f9726ca05f3c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i532640195bdb3c78(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i532640195bdb3c78(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61f4a19d1071bb23(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32, x6: R<2>) -> [[u8; 56]; 16] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let [mut x7_16, mut x7_24] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 56]; 16] = [[0u8; 56]; 16];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	let t0 = addrs_w(x7_16, live);
	x7_24 = x6;
	let t1 = addrs_w(x7_24, live);
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t2 = [[0u8; 56]; 16];
	let t3 = core::mem::transmute::<R<2>, [u32; 32]>(x7_16);
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x7_24);
	for j in 0..16 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t3[16 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44); (t2[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48); (t2[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52); }
	for j in 0..16 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i621bfe29fa52caec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i9485cf7ab08bfcc9(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = i793a484afe7d18bd(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `room_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i622a2942edaca56e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 9]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i19b9ecba5ac7d49b(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4: R<1> = R([vaddq_u32(x3[0], t3[0])]);
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8: R<1> = R([vcltq_u32(t7[0], x5[0])]);
			let t9 = splat(if x4 < 9u32 { u32::MAX } else { 0 });
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			t6 = R([vandq_u32(t6[0], t10[0])]);
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18: R<1> = R([vaddq_u32((*x2)[t11][0], t17[0])]);
			(*x2)[t11] = R([vbslq_u32(t6[0], t18[0], (*x2)[t11][0])]);
			let t19: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6231faa1e590e113(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i6033fd1f2df56c71(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = i5141dd4792a2304b(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = i82db13a05fa554d4(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = i82db13a05fa554d4(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = i82db13a05fa554d4(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = i82db13a05fa554d4(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i5141dd4792a2304b(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62936d87afe5b857(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x12: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = x2.wrapping_shr(3u32 as u32);
	x4 = if2b148b56e0cd067(l, lid0, live, x0, x1, x3);
	x5 = x3.wrapping_mul(8u32);
	x6 = x2.wrapping_sub(x5);
	if ((x6) == (0u32)) {
		res = splat(x4 as u32);
		return res;
	}
	let t0 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 1u32);
	if ((t0) == (1u32)) {
		let t1 = i232915115eac4db6(l, lid0, live, x0, x1, 2u32, x5.wrapping_shr(10u32 as u32));
		x7 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t1, x5 & 1023u32, 8u32);
		x8 = (!0u64).wrapping_shr((7u32.wrapping_sub(x6).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x7 = x7 & x8;
		x9 = !x7;
		x10 = (!((x9 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x9)) & 9259542123273814144u64;
		if ((((x10) & (x8))) == (0u64)) {
			x7 = (x7 & 71777214294589695u64).wrapping_add(x7.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x7 = (x7 & 281470681808895u64).wrapping_add(x7.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x7 = (x7 & 4294967295u64).wrapping_add(x7.wrapping_shr(32u64 as u32));
			res = splat(x4.wrapping_add(x7) as u32);
			return res;
		}
	}
	x11 = splat64(x4);
	x12 = x5.wrapping_add(1u32);
	loop {
		if !(x12 <= x2) { break; }
		let t2 = i05d971dbe78ad06f(l, lid0, live, x0, x1, 1u32, x12);
		x11 = x11 + t2;
		let t3 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	res = R([x11[0]]);
	return res;
}

/// `consolidate_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i629a3fdbf4ba0355(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie1fec8637276fbaf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie1fec8637276fbaf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8bbccd25488cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `k0_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8f00039284d42(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(144u64 as usize) as *const u8, t1, 152);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 152);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4c6ac821d056dfff(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = i4c6ac821d056dfff(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 152);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 152);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[16 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 152);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 152);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 152);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 152);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[16 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 152);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 152);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 16]>(t54);
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, ((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, x5);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 152);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 152);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[16 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 152);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 152);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[16 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[16 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 152);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 152);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t84, 152);
		i71ad8730d9fcc6f8(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 152);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 152));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 152);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 152));
}

/// `enc_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62ef088df2aa164c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x4 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = bits(&t3);
			if t4.count_ones() <= 2 {
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut x0_j: *const u8 = ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8;
					let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut x1_j: u32 = t7[j];
					let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut x2_j: u32 = t8[j];
					let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: bool = t9[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let t10: u32;
						if ((x1_j) < (8u32)) {
							t10 = x1_j;
						} else {
							t10 = 8u32;
						}
						if !(x4_j < t10) { break; }
						let mut t11: bool = x3_j;
						if !t11 {
							t11 = ((x0_j.wrapping_add((48u32.wrapping_add(x4_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x2_j;
						}
						x3_j = t11;
						let t12 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t13 = words1(x3);
					t13[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t13);
				}
				break;
			}
			let t14 = splat(8u32);
			let t15: R<1> = R([vcltq_u32(x1[0], t14[0])]);
			let mut t16 = Z1;
			let t17: R<1> = R([vandq_u32(t3[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t15[0])]);
			{
				t16 = R([vbslq_u32(t17[0], x1[0], t16[0])]);
			}
			{
				t16 = R([vbslq_u32(t18[0], t14[0], t16[0])]);
			}
			let t19 = splat(x4);
			let t20: R<1> = R([vcltq_u32(t19[0], t16[0])]);
			t3 = R([vandq_u32(t3[0], t20[0])]);
			if !any(&t3) { break; }
			let t21 = x0 + splat64(48u32.wrapping_add(x4) as u64);
			let t22 = lda_u8(t21, t3);
			let t23: R<1> = R([vceqq_u32(t22[0], x2[0])]);
			let t24: R<1> = R([vorrq_u32(x3[0], t23[0])]);
			x3 = R([vbslq_u32(t3[0], t24[0], x3[0])]);
			let t25: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t26 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t27: R<1> = R([vmvnq_u32(x3[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
		{
			let t31 = splat(2u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = x0 + splat64(48u64);
			let t33 = lda_u8(t32, t30);
			let t34: R<1> = R([vceqq_u32(t33[0], t0[0])]);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t30[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t30[0], t34[0])]);
			{
				let t38 = splat(1u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				t35 = R([vbslq_u32(t37[0], t0[0], t35[0])]);
			}
			t28 = R([vbslq_u32(t30[0], t35[0], t28[0])]);
		}
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i632e2d36fc65f8e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = i11b5aa44193b293b(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = i11b5aa44193b293b(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i908827ea1b0c6400(l, lid0, live, x0, x2, x5);
				let t6 = i908827ea1b0c6400(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = i53f89ed53bbbd980(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = i53f89ed53bbbd980(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i633d4cdf0e36542a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 200]; 16] {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut x5_j: u64 = (t4[16 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x5);
				t6[j] = x5_j as u32;
				t6[16 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x5[r])));
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = i835d781dfc0a46b5(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..16 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `intern_made_hash_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63ca752fdd884c65(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub((t1.wrapping_add(324usize) as *const u32).read_unaligned());
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6413513516dfe483(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = i3a009b85300785f3(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64171258a33c2bed(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6470096a048fcbf9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = ia81eba4c8d929ec7(l, lid0, live, t0, t1, x2, x4);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x12 = Z1;
	x13 = i0261642ae7b464aa(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
	let mut t4 = live;
	loop {
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x13[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let mut t7 = Z1;
		let t8 = if813f80f60be7217(l, lid0, t4, arg0, x1, x13);
		let t9: R<1> = R([vmvnq_u32(t8[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		if any(&t10) {
			t7 = R([vorrq_u32(t7[0], t10[0])]);
		}
		let t11: R<1> = R([vbicq_u32(vandq_u32(t4[0], live[0]), t7[0])]);
		if any(&t11) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t12: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t13 = splat64(arg0 as usize as u64);
					let t14 = splat(x14);
					let t15 = i694e1522b53c85dd(l, lid0, t11, t13, t1, x13, t14);
					let t16 = bits(&t11);
					if t16.count_ones() <= 2 {
						let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
						let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
						let mut t19 = t16;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t17[j], x14, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64);
						}
					} else {
						let t20 = splat64(x6 as usize as u64);
						let t21 = splat(x14);
						ib268247b768f5e80(l, lid0, t11, t20, t12, t21, t15);
					}
					let t22 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t23: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t24 = splat64(x6 as usize as u64);
				i84f4132c5a021e4d(l, lid0, t11, t24, t23, x5);
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t27[0], t11[0])]);
			if any(&t28) {
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t11);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t11, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t11[0])]);
		}
		let t35: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t36 = i0261642ae7b464aa(l, lid0, t35, x11.as_mut_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `enc_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b748e93d5fad5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i44ecaa5fe41c6be1(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_perm`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bf722434a89e9e(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(x1[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t6[0], x0[0])]);
		t3 = R([vbslq_u32(t4[0], t7[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x0[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64c15a4f7fd4d551(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i89862a7674892ff4(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

