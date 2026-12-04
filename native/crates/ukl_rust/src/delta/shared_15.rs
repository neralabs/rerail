//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_walk`.
pub(super) unsafe fn i5d718e50cc62c181(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z2; 16];
	let [mut x4, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
			t10 = t10 & live;
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = t10 & t12;
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z2;
		x6 = t14;
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(x4);
			let t18 = words2(x2);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i72547d548afc46df(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23 = cne_r(x7, t13);
			t22 = t22 & t23;
			if !any(&t22) { break; }
			let t24: R<2>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = words4(x4);
				let t27 = words2(x7);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = regs2(t28);
			} else {
				t24 = i13b170812632ec14(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32 = ceq_r(t24, t31);
			let t33 = t22 & t32;
			{
				let t34 = ceq_r(x6, t14);
				let mut t35 = Z2;
				let t36 = t33 & t34;
				let t37 = t33 & !t34;
				{
					t35 = bsl_r(t36, x7, t35);
				}
				{
					t35 = bsl_r(t37, x5, t35);
				}
				x5 = bsl_r(t33, t35, x5);
				let t38 = x6;
				x6 = x6 - t33;
			}
			let t39 = t22 & live;
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words4(x4);
				let t43 = words2(x2);
				let t44 = words2(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = regs2(t45);
			} else {
				t40 = ib76dbaa90689c1a3(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49 = cne_r(x6, t48);
		let t50 = live & t49;
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t51, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t52 = splat(5u32);
				res = bsl_r(t51, t52, res);
				live = live & !t51;
				t51 = t51 & live;
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = t51 & t53;
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<2>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = words4(x4);
				let t57 = words2(x5);
				let mut t58 = [0u32; 8];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t58);
			} else {
				t54 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x5, 29u32);
			}
			let t61 = cne_r(t54, t13);
			let t62 = live & t61;
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t63, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t64 = splat(6u32);
					res = bsl_r(t63, t64, res);
					live = live & !t63;
					t63 = t63 & live;
					if any(&t63) {
						let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t63 = t63 & t65;
					}
					if !any(&t63) { break; }
				}
			}
			if any(&live) {
				let t66: R<2>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = words4(x4);
					let t69 = words2(x2);
					let mut t70 = [0u32; 8];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = regs2(t70);
				} else {
					t66 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x2, 28u32);
				}
				let t73 = cne_r(t66, t13);
				let t74 = live & t73;
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t75, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t76 = splat(7u32);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
						t75 = t75 & live;
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = t75 & t77;
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = ie16778ff97bc9799(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79 = cne_r(x9, t13);
						let t80 = t78 & t79;
						{
							res = bsl_r(t80, x9, res);
							live = live & !t80;
						}
						t78 = t78 & live;
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = t78 & t81;
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						let t82 = ix_on(live, t0);
						let t83 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t82, 200);
						let t84 = cat_w(lo(x2), Z2);
						let t85 = splat64(0i64 as u64);
						i571f21e067fb231a(l, lid0, live, x1b, x1i, 0u32, t83, t84, x8, 0i64, t85, t85);
						let t86: R<2>;
						let t87 = bits(&live);
						if t87.count_ones() <= 2 {
							let t88 = words4(x4);
							let t89 = words2(x5);
							let mut t90 = [0u32; 8];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], 30u32);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = regs2(t90);
						} else {
							t86 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x5, 30u32);
						}
						x10 = t86;
						let t93 = cne_r(x10, t13);
						let t94 = live & t93;
						if any(&t94) {
							let mut t95 = t94;
							loop {
								let t96 = splat((-1i32) as u32);
								x11 = i44a5b60c7a81188f(l, lid0, t95, x0b, x0i, x1b, x1i, x2, t96, x10, &mut (*x3));
								let t97 = cne_r(x11, t13);
								let t98 = t95 & t97;
								{
									res = bsl_r(t98, x11, res);
									live = live & !t98;
								}
								t95 = t95 & live;
								if any(&t95) {
									let t99 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t95 = t95 & t99;
								}
								if !any(&t95) { break; }
							}
						}
						if any(&live) {
							let t100: R<2>;
							let t101 = bits(&live);
							if t101.count_ones() <= 2 {
								let t102 = words4(x4);
								let t103 = words2(x2);
								let mut t104 = [0u32; 8];
								let mut t105 = t101;
								while t105 != 0 {
									let j = t105.trailing_zeros() as usize;
									t105 &= t105 - 1;
									let t106 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], 27u32);
									t104[j] = vgetq_lane_u32::<0>(t106[0]);
								}
								t100 = regs2(t104);
							} else {
								t100 = i7f7e7f8eb739d3e6(l, lid0, live, x4, x2, 27u32);
							}
							x12 = t100;
							let t107 = ceq_r(x12, t13);
							let t108 = live & t107;
							{
								res = bsl_r(t108, t13, res);
								live = live & !t108;
							}
							if any(&live) {
								let t109: R<2>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = words4(x4);
									let t112 = words2(x12);
									let mut t113 = [0u32; 8];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j]);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = regs2(t113);
								} else {
									t109 = id0fda6ac88ec5cb5(l, lid0, live, x4, x12);
								}
								let t116 = splat(23u32);
								let t117 = cne_r(t109, t116);
								let t118 = live & t117;
								if any(&t118) {
									let mut t119 = t118;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t119, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t120 = splat(8u32);
										res = bsl_r(t119, t120, res);
										live = live & !t119;
										t119 = t119 & live;
										if any(&t119) {
											let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t119 = t119 & t121;
										}
										if !any(&t119) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									let t122: R<2>;
									let t123 = bits(&live);
									if t123.count_ones() <= 2 {
										let t124 = words4(x4);
										let t125 = words2(x12);
										let mut t126 = [0u32; 8];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = regs2(t126);
									} else {
										t122 = i72547d548afc46df(l, lid0, live, x4, x12);
									}
									x14 = t122;
									let mut t129 = live;
									loop {
										let t130 = cne_r(x14, t13);
										t129 = t129 & t130;
										if !any(&t129) { break; }
										let mut t131 = Z2;
										let t132: R<2>;
										let t133 = bits(&t129);
										if t133.count_ones() <= 2 {
											let t134 = words4(x4);
											let t135 = words2(x14);
											let mut t136 = [0u32; 8];
											let mut t137 = t133;
											while t137 != 0 {
												let j = t137.trailing_zeros() as usize;
												t137 &= t137 - 1;
												let t138 = i634a554b1170625f(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j]);
												t136[j] = vgetq_lane_u32::<0>(t138[0]);
											}
											t132 = regs2(t136);
										} else {
											t132 = i221d7c11e4a5eef4(l, lid0, t129, x4, x14);
										}
										let t139 = !t132;
										let t140 = t129 & t139;
										if any(&t140) {
											t131 = t131 | t140;
										}
										let t141: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t129[r], live[r]), t131[r])));
										if any(&t141) {
											let t142: R<2>;
											let t143 = bits(&t141);
											if t143.count_ones() <= 2 {
												let t144 = words4(x4);
												let t145 = words2(x14);
												let mut t146 = [0u32; 8];
												let mut t147 = t143;
												while t147 != 0 {
													let j = t147.trailing_zeros() as usize;
													t147 &= t147 - 1;
													let t148 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
													t146[j] = vgetq_lane_u32::<0>(t148[0]);
												}
												t142 = regs2(t146);
											} else {
												t142 = id0fda6ac88ec5cb5(l, lid0, t141, x4, x14);
											}
											x15 = t142;
											let t149 = splat(25u32);
											let t150 = ceq_r(x15, t149);
											let t151 = t141 & t150;
											if any(&t151) {
												let mut t152 = t151;
												loop {
													let t153 = ix_on(t152, t0);
													let t154 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t153, 200);
													x16 = ie9e0c6403afeb9c0(l, lid0, t152, x0b, x0i, x1b, x1i, x2, x13, t154, x14, &mut (*x3));
													let t155 = cne_r(x16, t13);
													let t156 = t152 & t155;
													{
														res = bsl_r(t156, x16, res);
														live = live & !t156;
													}
													t152 = t152 & live;
													if any(&t152) {
														let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t152 = t152 & t157;
													}
													if !any(&t152) { break; }
												}
											}
											let t158 = t141 & !t150;
											if any(&t158) {
												let t159 = splat(26u32);
												let t160 = ceq_r(x15, t159);
												let t161 = t158 & t160;
												if any(&t161) {
													let t162: R<2>;
													let t163 = bits(&t161);
													if t163.count_ones() <= 2 {
														let t164 = words4(x4);
														let t165 = words2(x14);
														let mut t166 = [0u32; 8];
														let mut t167 = t163;
														while t167 != 0 {
															let j = t167.trailing_zeros() as usize;
															t167 &= t167 - 1;
															let t168 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j], 33u32);
															t166[j] = vgetq_lane_u32::<0>(t168[0]);
														}
														t162 = regs2(t166);
													} else {
														t162 = i7f7e7f8eb739d3e6(l, lid0, t161, x4, x14, 33u32);
													}
													x17 = t162;
													let t169 = ceq_r(x17, t13);
													let t170 = t161 & t169;
													if any(&t170) {
														let mut t171 = t170;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t171, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t172 = splat(9u32);
															res = bsl_r(t171, t172, res);
															live = live & !t171;
															t171 = t171 & live;
															if any(&t171) {
																let t173 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t171 = t171 & t173;
															}
															if !any(&t171) { break; }
														}
													}
													let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t131[r])));
													if any(&t174) {
														let t175: R<2>;
														let t176 = bits(&t174);
														if t176.count_ones() <= 2 {
															let t177 = words4(x4);
															let t178 = words2(x17);
															let mut t179 = [0u32; 8];
															let mut t180 = t176;
															while t180 != 0 {
																let j = t180.trailing_zeros() as usize;
																t180 &= t180 - 1;
																let t181 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t177[8 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
																t179[j] = vgetq_lane_u32::<0>(t181[0]);
															}
															t175 = regs2(t179);
														} else {
															t175 = id0fda6ac88ec5cb5(l, lid0, t174, x4, x17);
														}
														let t182 = cne_r(t175, t149);
														let t183 = t174 & t182;
														if any(&t183) {
															let mut t184 = t183;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t184, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t185 = splat(10u32);
																res = bsl_r(t184, t185, res);
																live = live & !t184;
																t184 = t184 & live;
																if any(&t184) {
																	let t186 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t184 = t184 & t186;
																}
																if !any(&t184) { break; }
															}
														}
														let t187: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t131[r])));
														if any(&t187) {
															let mut t188 = t187;
															loop {
																let t189 = ix_on(t188, t0);
																let t190 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t189, 200);
																x18 = ie9e0c6403afeb9c0(l, lid0, t188, x0b, x0i, x1b, x1i, x2, x13, t190, x17, &mut (*x3));
																let t191 = cne_r(x18, t13);
																let t192 = t188 & t191;
																{
																	res = bsl_r(t192, x18, res);
																	live = live & !t192;
																}
																t188 = t188 & live;
																if any(&t188) {
																	let t193 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t188 = t188 & t193;
																}
																if !any(&t188) { break; }
															}
														}
													}
												}
												let t194 = t158 & !t160;
												if any(&t194) {
													let t195 = splat(27u32);
													let t196 = ceq_r(x15, t195);
													let t197 = t194 & t196;
													if any(&t197) {
														let t198: R<2>;
														let t199 = bits(&t197);
														if t199.count_ones() <= 2 {
															let t200 = words4(x4);
															let t201 = words2(x14);
															let mut t202 = [0u32; 8];
															let mut t203 = t199;
															while t203 != 0 {
																let j = t203.trailing_zeros() as usize;
																t203 &= t203 - 1;
																let t204 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t200[8 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8, t201[j], 35u32);
																t202[j] = vgetq_lane_u32::<0>(t204[0]);
															}
															t198 = regs2(t202);
														} else {
															t198 = i7f7e7f8eb739d3e6(l, lid0, t197, x4, x14, 35u32);
														}
														x19 = t198;
														let t205 = ceq_r(x19, t13);
														let t206 = t197 & t205;
														if any(&t206) {
															let mut t207 = t206;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t207, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t208 = splat(11u32);
																res = bsl_r(t207, t208, res);
																live = live & !t207;
																t207 = t207 & live;
																if any(&t207) {
																	let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t207 = t207 & t209;
																}
																if !any(&t207) { break; }
															}
														}
														let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t197[r], live[r]), t131[r])));
														if any(&t210) {
															let t211 = ix_on(t210, t0);
															let t212 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t211, 200);
															let t213 = sx64(x13);
															let t214 = ix_on(t210, t0);
															let t215 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t214, 200);
															let t216: R<4>;
															let t217 = bits(&t210);
															if t217.count_ones() <= 2 {
																let t218 = words2(x19);
																let mut t219 = [0u32; 16];
																let mut t220 = t217;
																while t220 != 0 {
																	let j = t220.trailing_zeros() as usize;
																	t220 &= t220 - 1;
																	let t221 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t218[j]);
																	let t222: u64 = t221 as u64;
																	t219[j] = t222 as u32;
																	t219[8 + j] = (t222 >> 32) as u32;
																}
																t216 = regs4(t219);
															} else {
																t216 = i30b1449c4dfc3628(l, lid0, t210, x0b, x0i, x19);
															}
															let t223 = cat_w(lo(x2), Z2);
															i571f21e067fb231a(l, lid0, t210, x1b, x1i, 1u32, t212, t223, t213, (-1i32) as i64, t215, t216);
															x20 = 0u32;
															let mut t224 = t210;
															loop {
																let t225 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t224 = t224 & t225;
																if !any(&t224) { break; }
																let t226: u32;
																if ((x20) == (0u32)) {
																	t226 = 34u32;
																} else {
																	t226 = 36u32;
																}
																let t227: R<2>;
																let t228 = bits(&t224);
																if t228.count_ones() <= 2 {
																	let t229 = words4(x4);
																	let t230 = words2(x14);
																	let mut t231 = [0u32; 8];
																	let mut t232 = t228;
																	while t232 != 0 {
																		let j = t232.trailing_zeros() as usize;
																		t232 &= t232 - 1;
																		let t233 = i93b78ff77f687597(l, lid0, splat(u32::MAX), ((t229[8 + j] as u64) << 32 | t229[j] as u64) as usize as *const u8, t230[j], t226);
																		t231[j] = vgetq_lane_u32::<0>(t233[0]);
																	}
																	t227 = regs2(t231);
																} else {
																	t227 = i7f7e7f8eb739d3e6(l, lid0, t224, x4, x14, t226);
																}
																x21 = t227;
																let t234 = ceq_r(x21, t13);
																let t235 = t224 & t234;
																if any(&t235) {
																	let mut t236 = t235;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t236, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t237 = splat(12u32);
																		res = bsl_r(t236, t237, res);
																		live = live & !t236;
																		t236 = t236 & live;
																		if any(&t236) {
																			let t238 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t236 = t236 & t238;
																		}
																		if !any(&t236) { break; }
																	}
																}
																let t239 = t224 & live;
																if any(&t239) {
																	let t240 = ix_on(t239, t0);
																	let t241 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t240, 200);
																	let t242 = sx64(x13);
																	let t243 = cat_w(lo(x2), Z2);
																	let t244 = splat64((x20 as i64) as u64);
																	let t245 = cat_w(lo(x21), Z2);
																	i571f21e067fb231a(l, lid0, t239, x1b, x1i, 2u32, t241, t243, t242, (-1i32) as i64, t244, t245);
																	let mut t246 = t239;
																	loop {
																		x22 = iaa7e349438f01c96(l, lid0, t246, x0b, x0i, x1b, x1i, x21, &mut (*x3));
																		let t247 = cne_r(x22, t13);
																		let t248 = t246 & t247;
																		{
																			res = bsl_r(t248, x22, res);
																			live = live & !t248;
																		}
																		t246 = t246 & live;
																		if any(&t246) {
																			let t249 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t246 = t246 & t249;
																		}
																		if !any(&t246) { break; }
																	}
																}
																let t250 = t224 & live;
																let t251 = x20;
																x20 = x20.wrapping_add(1u32);
																t224 = t224 & live;
															}
														}
													}
													let t252 = t194 & !t196;
													if any(&t252) {
														let mut t253 = t252;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t253, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t254 = splat(13u32);
															res = bsl_r(t253, t254, res);
															live = live & !t253;
															t253 = t253 & live;
															if any(&t253) {
																let t255 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t253 = t253 & t255;
															}
															if !any(&t253) { break; }
														}
													}
												}
											}
											let t256: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t141[r], live[r]), t131[r])));
											if any(&t256) {
												let t257 = x13;
												x13 = x13 - t256;
											}
										}
										let t258 = t129 & live;
										let t259: R<2>;
										let t260 = bits(&t258);
										if t260.count_ones() <= 2 {
											let t261 = words4(x4);
											let t262 = words2(x12);
											let t263 = words2(x14);
											let mut t264 = [0u32; 8];
											let mut t265 = t260;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												let t266 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t261[8 + j] as u64) << 32 | t261[j] as u64) as usize as *const u8, t262[j], t263[j]);
												t264[j] = vgetq_lane_u32::<0>(t266[0]);
											}
											t259 = regs2(t264);
										} else {
											t259 = ib76dbaa90689c1a3(l, lid0, t258, x4, x12, x14);
										}
										x14 = bsl_r(t258, t259, x14);
										t129 = t129 & live;
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
										live = live & !live;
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

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn i5d9fea6a4043207c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i5dff316fc1db7073(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i99da79998611ed9f(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `chains_count_items_inner`.
pub(super) unsafe fn i5dffad60e31c13e7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = id298b33f7019bc12(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id298b33f7019bc12(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ukl_stc_u32`.
pub(super) unsafe fn i5e2abd9e06a7ee54(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `sk_label_remove`.
pub(super) unsafe fn i5e79fc73b24d01df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t2 = !t1;
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		x3 = i286f656df1121ce3(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z4;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_w(t7, x2_w, t6);
		}
		{
			t6 = bsl_w(t8, x4, t6);
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = t11 | t12;
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = words4(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words2(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27 = live & t26;
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
pub(super) unsafe fn i5e985ed3fe41e709(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_wave`.
pub(super) unsafe fn i5ea6efd146c1e7fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i3235ebf0dfd9f4aa(l, lid0, live, t0, x1);
	let t2 = splat(20u32);
	let t3 = t1 + t2;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `wave_head_settle_inner`.
pub(super) unsafe fn i5eac7de3e649b6ae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let [mut x19, mut x20, mut x21, mut x23, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31] = [Z2; 10];
	let [mut x24, mut x25, mut x32] = [Z4; 3];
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16 = splat(1610612737u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z2;
			let t21 = i3440cf059c1b5924(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = i72803df6c5acb82f(l, lid0, live, t24, t23, t25);
			x20 = i37d536e85cd75f23(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = i7c63572b443c778e(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i3155d5f1660c1e67(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32);
			let t29 = splat(4294967295u32);
			let t30 = cne_r(x20, t29);
			let t31 = live & t30;
			if any(&t31) {
				x23 = i460497e2191b66b0(l, lid0, t31, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = words2(x19);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x11, t34[j]);
						t35[j] = t37;
					}
					t32 = regs2(t35);
				} else {
					let t38 = splat64(x11 as usize as u64);
					t32 = icbe997ebadc373c4(l, lid0, t31, t38, x19);
				}
				x24 = i715abe5b6aa54eb5(l, lid0, t31, arg0, x14, x16, x23, t32, x20);
				let t39 = splat(4u32);
				let t40 = t39 * x23;
				let t41 = splat(1u32);
				let t42 = t40 + t41;
				let t43 = t39 * t42;
				let t44 = splat(384u32);
				let t45 = t44 + t43;
				let t46 = ix_on(t31, t45);
				let t47 = ld_u32(x16 as *const u8, t46, 1);
				let t48 = sx64(t47);
				x25 = x24 + t48;
				let t49 = lt64s(x25, splat64(0i64 as u64));
				let t50 = t31 & t49;
				if any(&t50) {
					let t51: R<4>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 16];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t56: u64 = t55 as usize as u64;
							t53[j] = t56 as u32;
							t53[8 + j] = (t56 >> 32) as u32;
						}
						t51 = regs4(t53);
					} else {
						let t57 = if760e5411abc21d8(l, lid0, t50, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t51 = splat64(t57 as usize as u64);
					}
					i2329d7a816eb4e40(l, lid0, t50, t51, arg5, 3u32);
					live = live & !t50;
				}
				let t58 = t31 & live;
				if any(&t58) {
					let t59: R<2> = lo(x24);
					let t60 = t39 * x23;
					let t61 = splat(2u32);
					let t62 = t60 + t61;
					let t63 = t39 * t62;
					let t64 = t44 + t63;
					let t65 = words2(t64);
					stj_u32(t58, t59, |j| (x16 as *mut u8).add(t65[j] as usize * 1));
					let t66 = eq64(x24, splat64(0i64 as u64));
					let t67 = eq64(x25, splat64(0i64 as u64));
					let t68: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r])));
					let t69: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t67[r])));
					let t70 = ceq_r(t68, t69);
					let t71 = t58 & t70;
					{
						let t72: R<2>;
						let t73 = bits(&t71);
						if t73.count_ones() <= 2 {
							let mut t74 = [0u32; 8];
							let mut t75 = t73;
							while t75 != 0 {
								let j = t75.trailing_zeros() as usize;
								t75 &= t75 - 1;
								let t76 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t74[j] = t76;
							}
							t72 = regs2(t74);
						} else {
							let t77 = splat64(x15 as usize as u64);
							t72 = i3440cf059c1b5924(l, lid0, t71, t77, t0, t12);
						}
						let t78 = splat(1879048190u32);
						let t79 = words2(t72);
						stj_u32(t71, t78, |j| (x15 as *mut u8).add(t79[j] as usize * 1));
					}
				}
			}
			let t80 = live & !t30;
			if any(&t80) {
				let t81: R<2>;
				let t82 = bits(&t80);
				if t82.count_ones() <= 2 {
					let mut t83 = [0u32; 8];
					let mut t84 = t82;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
						t83[j] = t85;
					}
					t81 = regs2(t83);
				} else {
					let t86 = splat64(x15 as usize as u64);
					let t87 = splat(2u32);
					t81 = i3440cf059c1b5924(l, lid0, t80, t86, t0, t87);
				}
				let t88 = ix_on(t80, t81);
				let t89 = ld_u32(x15 as *const u8, t88, 1);
				let t90 = splat(0i32 as u32);
				let t91: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t89[r]), vreinterpretq_s32_u32(t90[r]))));
				let t92 = t80 & t91;
				let mut t93: R<2> = t91;
				if any(&t92) {
					let t94: R<2>;
					let t95 = bits(&t92);
					if t95.count_ones() <= 2 {
						let mut t96 = [0u32; 8];
						let mut t97 = t95;
						while t97 != 0 {
							let j = t97.trailing_zeros() as usize;
							t97 &= t97 - 1;
							let t98 = i76649c5a99dbdd2d(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t96[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t94 = regs2(t96);
					} else {
						t94 = i015342814b0e3cb0(l, lid0, t92, x11, x14, x15, t0, x17);
					}
					let t99 = cne_r(t94, t29);
					t93 = bsl_r(t92, t99, t93);
				}
				let t100 = t80 & t93;
				if any(&t100) {
					let t101: R<2>;
					let t102 = bits(&t100);
					if t102.count_ones() <= 2 {
						let mut t103 = [0u32; 8];
						let mut t104 = t102;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i76649c5a99dbdd2d(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t103[j] = vgetq_lane_u32::<0>(t105[0]);
						}
						t101 = regs2(t103);
					} else {
						t101 = i015342814b0e3cb0(l, lid0, t100, x11, x14, x15, t0, x17);
					}
					x26 = t101;
					let t106 = splat(2147483647u32);
					x27 = x21 & t106;
					let t107 = i460497e2191b66b0(l, lid0, t100, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, x27, x17, x18);
					x28 = cne_r(t107, t29);
					x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t108 = splat(x18.wrapping_mul(8u32));
					let t109 = t108 + x27;
					let t110: R<2>;
					let t111 = bits(&t100);
					if t111.count_ones() <= 2 {
						let t112 = words2(t109);
						let mut t113 = [0u32; 8];
						let mut t114 = t111;
						while t114 != 0 {
							let j = t114.trailing_zeros() as usize;
							t114 &= t114 - 1;
							let t115 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t112[j]);
							t113[j] = if t115 { u32::MAX } else { 0 };
						}
						t110 = regs2(t113);
					} else {
						let t116 = splat64(x14 as usize as u64);
						t110 = i8012ae76150c141c(l, lid0, t100, t116, t109);
					}
					let t117 = splat(if (t28.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t118 = t110 & t117;
					let t119 = t100 & t118;
					if any(&t119) {
						x30 = i460497e2191b66b0(l, lid0, t119, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
						let t120: R<2>;
						let t121 = bits(&t119);
						if t121.count_ones() <= 2 {
							let t122 = words2(x19);
							let mut t123 = [0u32; 8];
							let mut t124 = t121;
							while t124 != 0 {
								let j = t124.trailing_zeros() as usize;
								t124 &= t124 - 1;
								let t125 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x11, t122[j]);
								t123[j] = t125;
							}
							t120 = regs2(t123);
						} else {
							let t126 = splat64(x11 as usize as u64);
							t120 = icbe997ebadc373c4(l, lid0, t119, t126, x19);
						}
						x31 = ice4bd5b9adead84d(l, lid0, t119, arg0, x14, x16, x30, t120, x26);
						let t127 = splat(4u32);
						let t128 = t127 * x30;
						let t129 = splat(2u32);
						let t130 = t128 + t129;
						let t131 = t127 * t130;
						let t132 = splat(384u32);
						let t133 = t132 + t131;
						let t134 = ix_on(t119, t133);
						let t135 = ld_u32(x16 as *const u8, t134, 1);
						let t136 = t29 - t135;
						x32 = cat_w(lo(t136), Z2);
						let t137 = ceq_r(x31, t29);
						let t138 = t119 & !t137;
						let mut t139: R<2> = t137;
						if any(&t138) {
							let t140: R<2>;
							let t141 = bits(&t138);
							if t141.count_ones() <= 2 {
								let t142 = words2(x26);
								let mut t143 = [0u32; 8];
								let mut t144 = t141;
								while t144 != 0 {
									let j = t144.trailing_zeros() as usize;
									t144 &= t144 - 1;
									let t145 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t142[j], 2u32);
									t143[j] = t145;
								}
								t140 = regs2(t143);
							} else {
								let t146 = splat64(x14 as usize as u64);
								t140 = iac98e9ce7091c25a(l, lid0, t138, t146, x26, 2u32);
							}
							let t147: R<2>;
							let t148 = bits(&t138);
							if t148.count_ones() <= 2 {
								let t149 = words2(x26);
								let mut t150 = [0u32; 8];
								let mut t151 = t148;
								while t151 != 0 {
									let j = t151.trailing_zeros() as usize;
									t151 &= t151 - 1;
									let t152 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t149[j], 1u32);
									t150[j] = t152;
								}
								t147 = regs2(t150);
							} else {
								let t153 = splat64(x14 as usize as u64);
								t147 = iac98e9ce7091c25a(l, lid0, t138, t153, x26, 1u32);
							}
							let t154 = splat(1u32);
							let t155 = t147 - t154;
							let t156 = splat64(arg0 as usize as u64);
							let t157 = ib22974c45b223b2c(l, lid0, t138, t156, t140, x31, t155);
							let t158 = lt64s(t157, x32);
							t139 = bsl_r(t138, t158, t139);
						}
						x29 = bsl_r(t119, t139, x29);
					}
					let t159 = x28 | x29;
					let t160 = t100 & t159;
					{
						let t161: R<2>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let mut t163 = [0u32; 8];
							let mut t164 = t162;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t163[j] = t165;
							}
							t161 = regs2(t163);
						} else {
							let t166 = splat64(x15 as usize as u64);
							t161 = i3440cf059c1b5924(l, lid0, t160, t166, t0, t12);
						}
						let t167 = splat(1879048191u32);
						let t168 = words2(t161);
						stj_u32(t160, t167, |j| (x15 as *mut u8).add(t168[j] as usize * 1));
					}
				}
			}
		}
	}
}

/// `runs_same`.
pub(super) unsafe fn i5eb7d00ccccb48d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i41f7a573c6422e95(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x3);
		let t2 = i6f40dc79b0e1cf37(l, lid0, live, x0, x2, x3);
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

/// `runs_nets`.
#[inline]
pub(super) unsafe fn i5ec5b396dcd46c47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `ch_pattern_hash`.
#[inline]
pub(super) unsafe fn i5ed37f2b5d2ace2c(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i5ee4cb4d69e8beb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(t23);
			let t34 = words2(t25);
			let t35 = words2(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ib1aa4692930c7f40(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			i1e129e640230e06e(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38 = x8 + t37;
		let t39 = x8 + t24;
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41 = t39 + t40;
		let t42 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i5f254c85d9d175fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i5f70eb002443962f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t8 & t2;
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = bsl_r(t2, t10, res);
			live = live & !t2;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		return res;
	}
	res
}

/// `sha_block`.
pub(super) unsafe fn i5ff0710f83c6c704(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<2>; 64] = [Z2; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12 = t9 ^ t11;
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t13][r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
		x14 = t12 ^ t14;
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19 = t16 ^ t18;
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t20][r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		x15 = t19 ^ t21;
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23 = x6[t22] + x14;
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25 = t23 + x6[t24];
		let t26 = t25 + x15;
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31 = t29 ^ t30;
		let t32 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = t31 ^ t32;
		let t33 = x20 & x21;
		let t34 = !x20;
		let t35 = t34 & x22;
		x26 = t33 ^ t35;
		let t36 = x23 + x25;
		let t37 = t36 + x26;
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39 = t37 + t38;
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = t39 + x6[t40];
		let t41 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43 = t41 ^ t42;
		let t44 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = t43 ^ t44;
		let t45 = x16 & x17;
		let t46 = x16 & x18;
		let t47 = t45 ^ t46;
		let t48 = x17 & x18;
		x29 = t47 ^ t48;
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = x19 + x27;
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49 = x27 + x28;
		x16 = t49 + x29;
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52 = t51 + x16;
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t52[1]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54 = t53 + x17;
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t54[1]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56 = t55 + x18;
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t56[1]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58 = t57 + x19;
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t58[1]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60 = t59 + x20;
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t60[1]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62 = t61 + x21;
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t62[1]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64 = t63 + x22;
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t64[1]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66 = t65 + x23;
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t66[1]));
}

/// `sk_reading`.
pub(super) unsafe fn i6009542a2b65a4a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut [R<4>; 3]) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u64 = 0;
	let mut x21: u64 = 0;
	let mut x24: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x5, mut x9, mut x11] = [Z2; 3];
	let [mut x6, mut x7, mut x8, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x22, mut x23, mut x25, mut x26, mut x27, mut x29, mut x30] = [Z4; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words2(t0);
	stj_u32(live, x1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words2(t0);
	stj_u32(live, x2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words2(t0);
	stj_u8(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		x5 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			t11 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t11;
		let t18 = splat64(0u64);
		x7 = t18;
		x8 = t18;
		let t19 = Z2;
		x9 = t19;
		x10 = 0u32;
		loop {
			if !(x10 < 256u32) { break; }
			x11 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			let t20: R<4>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let t22 = words2(x11);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ie4a2ab6ed93f6271(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = regs4(t23);
			} else {
				t20 = i37d3393ec7c5d0aa(l, lid0, live, x11);
			}
			x7 = x7 + t20;
			let t27 = ceq_r(x11, t19);
			let mut t28 = Z2;
			let t29 = live & t27;
			let t30 = live & !t27;
			{
				t28 = bsl_r(t29, t7, t28);
			}
			{
				t28 = bsl_r(t30, t19, t28);
			}
			x9 = x9 + t28;
			let t31 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 256u32) { break; }
			let t32: R<4>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[8 + j] = (t38 >> 32) as u32;
				}
				t32 = regs4(t34);
			} else {
				t32 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<4>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = words4(t32);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[8 + j] = (t45 >> 32) as u32;
				}
				t39 = regs4(t42);
			} else {
				t39 = icd685fd906a1fa87(l, lid0, live, t32);
			}
			let t46: R<2> = lo(t39);
			x13 = sx64(t46);
			let t47 = lt64s(x13, splat64(0i64 as u64));
			let mut t48 = Z4;
			let t49 = live & t47;
			let t50 = live & !t47;
			{
				let t51 = splat64(0u64) - x13;
				t48 = bsl_w(t49, t51, t48);
			}
			{
				t48 = bsl_w(t50, x13, t48);
			}
			x14 = t48;
			let t52 = x14 * x14;
			let t53: R<4>;
			let t54 = bits(&live);
			if t54.count_ones() <= 2 {
				let t55 = words4(x8);
				let t56 = words4(t52);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = regs4(t57);
			} else {
				t53 = i439aef31cc1a78b9(l, lid0, live, x8, t52);
			}
			x8 = t53;
			let t61 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t62: R<4>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let mut t64 = [0u32; 16];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[8 + j] = (t68 >> 32) as u32;
			}
			t62 = regs4(t64);
		} else {
			t62 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t62;
		x16 = t18;
		x17 = t18;
		let t69 = ix_on(live, t0);
		let t70 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t69, 24);
		let t71: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t70[r])));
		let t72 = live & t71;
		{
			let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t72, t73, res);
			live = live & !t72;
		}
		if any(&live) {
			let t74 = ceq_r(x5, t19);
			let t75 = live & t74;
			if any(&t75) {
				let t76 = lt64(splat64(64u64), x15);
				let t77 = t75 & t76;
				{
					let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t77, t78, res);
					live = live & !t77;
				}
				let t79 = t75 & live;
				if any(&t79) {
					x18 = 0u64;
					let mut t80 = t79;
					loop {
						let t81 = lt64(splat64(x18), x15);
						let t82 = ix_on(t80, t0);
						let t83 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
						let t84 = tst_r(t83, t83);
						let t85 = t81 & t84;
						t80 = t80 & t85;
						if !any(&t80) { break; }
						let t86: R<4>;
						let t87 = bits(&t80);
						if t87.count_ones() <= 2 {
							let mut t88 = [0u32; 16];
							let mut t89 = t87;
							while t89 != 0 {
								let j = t89.trailing_zeros() as usize;
								t89 &= t89 - 1;
								let t90: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t91 = i5ad7abb50c6bcaf2(l, lid0, t90);
								let t92: u64 = t91;
								t88[j] = t92 as u32;
								t88[8 + j] = (t92 >> 32) as u32;
							}
							t86 = regs4(t88);
						} else {
							t86 = i08719beb2fe0c168(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t93: R<4>;
						let t94 = bits(&t80);
						if t94.count_ones() <= 2 {
							let mut t95 = [0u32; 16];
							let mut t96 = t94;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t98 = i5ad7abb50c6bcaf2(l, lid0, t97);
								let t99: u64 = t98;
								t95[j] = t99 as u32;
								t95[8 + j] = (t99 >> 32) as u32;
							}
							t93 = regs4(t95);
						} else {
							t93 = i08719beb2fe0c168(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x19 = t93;
						let t100 = lt64s(splat64(0i64 as u64), x19);
						let mut t101 = Z2;
						let t102 = t80 & t100;
						let t103 = t80 & !t100;
						{
							t101 = bsl_r(t102, t7, t101);
						}
						{
							t101 = bsl_r(t103, t19, t101);
						}
						let t104: R<2> = lo(t101);
						let t105 = x16 + cat_w(t104, Z2);
						x16 = bsl_w(t80, t105, x16);
						let t106 = x19 * x19;
						let t107 = x17 + t106;
						x17 = bsl_w(t80, t107, x17);
						let t108 = t80 & live;
						let t109 = x18;
						x18 = x18.wrapping_add(1u64);
					}
				}
			}
			let t110 = live & !t74;
			if any(&t110) {
				let t111 = ceq_r(x5, t7);
				let t112 = t110 & t111;
				if any(&t112) {
					let t113: R<4>;
					let t114 = bits(&t112);
					if t114.count_ones() <= 2 {
						let mut t115 = [0u32; 16];
						let mut t116 = t114;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t118 = i5ad7abb50c6bcaf2(l, lid0, t117);
							let t119: u64 = t118;
							t115[j] = t119 as u32;
							t115[8 + j] = (t119 >> 32) as u32;
						}
						t113 = regs4(t115);
					} else {
						t113 = i08719beb2fe0c168(l, lid0, t112, x4.as_mut_ptr() as *const u8, 0u32);
					}
					x20 = t18;
					x21 = 0u64;
					let mut t120 = t112;
					loop {
						let t121 = lt64(splat64(x21), x15);
						let t122 = ix_on(t120, t0);
						let t123 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t122, 24);
						let t124 = tst_r(t123, t123);
						let t125 = t121 & t124;
						t120 = t120 & t125;
						if !any(&t120) { break; }
						let t126: R<4>;
						let t127 = bits(&t120);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t131 = i5ad7abb50c6bcaf2(l, lid0, t130);
								let t132: u64 = t131;
								t128[j] = t132 as u32;
								t128[8 + j] = (t132 >> 32) as u32;
							}
							t126 = regs4(t128);
						} else {
							t126 = i08719beb2fe0c168(l, lid0, t120, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x22 = t126;
						x20 = x20 + x22;
						let t133 = eq64(x22, splat64(0u64));
						let t134: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x21 > 0u64 { u32::MAX } else { 0 }), t133[r])));
						let t135 = ge64(x20, splat64(4096u64));
						let t136 = t134 | t135;
						let t137 = t120 & t136;
						{
							let t138 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t137, t138, res);
							live = live & !t137;
						}
						let t139 = t120 & live;
						if any(&t139) {
							let t140: R<4>;
							let t141 = bits(&t139);
							if t141.count_ones() <= 2 {
								let mut t142 = [0u32; 16];
								let mut t143 = t141;
								while t143 != 0 {
									let j = t143.trailing_zeros() as usize;
									t143 &= t143 - 1;
									let t144: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t145 = i5ad7abb50c6bcaf2(l, lid0, t144);
									let t146: u64 = t145;
									t142[j] = t146 as u32;
									t142[8 + j] = (t146 >> 32) as u32;
								}
								t140 = regs4(t142);
							} else {
								t140 = i08719beb2fe0c168(l, lid0, t139, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x23 = t140;
							let t147 = x23 * x23;
							let t148 = x17 + t147;
							x17 = bsl_w(t139, t148, x17);
						}
						let t149 = t120 & live;
						let t150 = x21;
						x21 = x21.wrapping_add(1u64);
						t120 = t120 & live;
					}
					let t151 = t112 & live;
					if any(&t151) {
						x16 = bsl_w(t151, x15, x16);
					}
				}
				let t152 = t110 & !t111;
				if any(&t152) {
					let t153 = splat(2u32);
					let t154 = ceq_r(x5, t153);
					let t155 = t152 & t154;
					if any(&t155) {
						x24 = 0u64;
						let mut t156 = t155;
						loop {
							let t157 = lt64(splat64(x24), x15);
							let t158 = ix_on(t156, t0);
							let t159 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t158, 24);
							let t160 = tst_r(t159, t159);
							let t161 = t157 & t160;
							t156 = t156 & t161;
							if !any(&t156) { break; }
							let t162: R<4>;
							let t163 = bits(&t156);
							if t163.count_ones() <= 2 {
								let mut t164 = [0u32; 16];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t167 = i5ad7abb50c6bcaf2(l, lid0, t166);
									let t168: u64 = t167;
									t164[j] = t168 as u32;
									t164[8 + j] = (t168 >> 32) as u32;
								}
								t162 = regs4(t164);
							} else {
								t162 = i08719beb2fe0c168(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t162;
							let t169: R<4>;
							let t170 = bits(&t156);
							if t170.count_ones() <= 2 {
								let mut t171 = [0u32; 16];
								let mut t172 = t170;
								while t172 != 0 {
									let j = t172.trailing_zeros() as usize;
									t172 &= t172 - 1;
									let t173: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t174 = i5ad7abb50c6bcaf2(l, lid0, t173);
									let t175: u64 = t174;
									t171[j] = t175 as u32;
									t171[8 + j] = (t175 >> 32) as u32;
								}
								t169 = regs4(t171);
							} else {
								t169 = i08719beb2fe0c168(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x26 = t169;
							let t176 = ge64(x25, splat64(4294967296u64));
							let t177 = t156 & t176;
							{
								let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t177, t178, res);
								live = live & !t177;
							}
							let t179 = t156 & live;
							if any(&t179) {
								let t180 = lt64(splat64(0u64), x26);
								let t181 = t179 & t180;
								{
									let t182 = x16 + splat64(1u64);
									let t183 = x16;
									x16 = bsl_w(t181, t182, x16);
									let t184 = x26 * x26;
									let t185 = x17 + t184;
									x17 = bsl_w(t181, t185, x17);
								}
							}
							let t186 = t156 & live;
							let t187 = x24;
							x24 = x24.wrapping_add(1u64);
							t156 = t156 & live;
						}
						let t188 = t155 & live;
						if any(&t188) {
							let t189 = lt64(splat64(1024u64), x15);
							let t190 = t188 & t189;
							{
								let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t190, t191, res);
								live = live & !t190;
							}
						}
					}
					let t192 = t152 & !t154;
					if any(&t192) {
						let t193 = splat(3u32);
						let t194 = ceq_r(x5, t193);
						let t195 = t192 & t194;
						if any(&t195) {
							x27 = t18;
							x28 = 0u64;
							let mut t196 = t195;
							loop {
								let t197 = lt64(splat64(x28), x15);
								let t198 = ix_on(t196, t0);
								let t199 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t198, 24);
								let t200 = tst_r(t199, t199);
								let t201 = t197 & t200;
								t196 = t196 & t201;
								if !any(&t196) { break; }
								let t202: R<4>;
								let t203 = bits(&t196);
								if t203.count_ones() <= 2 {
									let mut t204 = [0u32; 16];
									let mut t205 = t203;
									while t205 != 0 {
										let j = t205.trailing_zeros() as usize;
										t205 &= t205 - 1;
										let t206: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t207 = i5ad7abb50c6bcaf2(l, lid0, t206);
										let t208: u64 = t207;
										t204[j] = t208 as u32;
										t204[8 + j] = (t208 >> 32) as u32;
									}
									t202 = regs4(t204);
								} else {
									t202 = i08719beb2fe0c168(l, lid0, t196, x4.as_mut_ptr() as *const u8, 0u32);
								}
								x29 = t202;
								x27 = x27 + x29;
								let t209 = eq64(x29, splat64(0u64));
								let t210: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x28 > 0u64 { u32::MAX } else { 0 }), t209[r])));
								let t211 = ge64(x27, splat64(256u64.wrapping_mul(32u64)));
								let t212 = t210 | t211;
								let t213 = t196 & t212;
								{
									let t214 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									res = bsl_r(t213, t214, res);
									live = live & !t213;
								}
								let t215 = t196 & live;
								if any(&t215) {
									let t216: R<4>;
									let t217 = bits(&t215);
									if t217.count_ones() <= 2 {
										let mut t218 = [0u32; 16];
										let mut t219 = t217;
										while t219 != 0 {
											let j = t219.trailing_zeros() as usize;
											t219 &= t219 - 1;
											let t220: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t221 = i5ad7abb50c6bcaf2(l, lid0, t220);
											let t222: u64 = t221;
											t218[j] = t222 as u32;
											t218[8 + j] = (t222 >> 32) as u32;
										}
										t216 = regs4(t218);
									} else {
										t216 = i08719beb2fe0c168(l, lid0, t215, x4.as_mut_ptr() as *const u8, 0u32);
									}
								}
								let t223 = t196 & live;
								let t224 = x28;
								x28 = x28.wrapping_add(1u64);
								t196 = t196 & live;
							}
							let t225 = t195 & live;
							if any(&t225) {
								let t226: R<4>;
								let t227 = bits(&t225);
								if t227.count_ones() <= 2 {
									let t228 = words4(x7);
									let t229 = words2(x9);
									let t230 = words4(x6);
									let mut t231 = [0u32; 16];
									let mut t232 = t227;
									while t232 != 0 {
										let j = t232.trailing_zeros() as usize;
										t232 &= t232 - 1;
										let t233 = i9573d799b0dcb8e8(l, lid0, splat(u32::MAX), (t228[8 + j] as u64) << 32 | t228[j] as u64, t229[j], (t230[8 + j] as u64) << 32 | t230[j] as u64);
										let t234: u64 = t233;
										t231[j] = t234 as u32;
										t231[8 + j] = (t234 >> 32) as u32;
									}
									t226 = regs4(t231);
								} else {
									t226 = ia92856104926a4ca(l, lid0, t225, x7, x9, x6);
								}
								x16 = bsl_w(t225, t226, x16);
								let t235: R<4>;
								let t236 = bits(&t225);
								if t236.count_ones() <= 2 {
									let t237 = words4(x6);
									let t238 = words4(x6);
									let mut t239 = [0u32; 16];
									let mut t240 = t236;
									while t240 != 0 {
										let j = t240.trailing_zeros() as usize;
										t240 &= t240 - 1;
										let t241 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t237[8 + j] as u64) << 32 | t237[j] as u64, (t238[8 + j] as u64) << 32 | t238[j] as u64);
										let t242: u64 = t241;
										t239[j] = t242 as u32;
										t239[8 + j] = (t242 >> 32) as u32;
									}
									t235 = regs4(t239);
								} else {
									t235 = i2854e9782280abb1(l, lid0, t225, x6, x6);
								}
								x30 = t235;
								let t243 = lt64(x8, x6);
								let mut t244 = Z4;
								let t245 = t225 & t243;
								let t246 = t225 & !t243;
								{
									t244 = bsl_w(t245, x6, t244);
								}
								{
									let t247 = lt64(x30, x8);
									let mut t248 = Z4;
									let t249 = t246 & t247;
									let t250 = t246 & !t247;
									{
										t248 = bsl_w(t249, x30, t248);
									}
									{
										t248 = bsl_w(t250, x8, t248);
									}
									t244 = bsl_w(t246, t248, t244);
								}
								x17 = bsl_w(t225, t244, x17);
							}
						}
						let t251 = t192 & !t194;
						{
							let t252 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t251, t252, res);
							live = live & !t251;
						}
					}
				}
			}
			if any(&live) {
				let t253 = ix_on(live, t0);
				let t254 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t253, 24);
				let t255: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t254[r])));
				let t256 = ix_on(live, t0);
				let t257 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t256, 24);
				let t258 = cne_r(t257, x2);
				let t259 = t255 | t258;
				let t260 = live & t259;
				{
					let t261 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t260, t261, res);
					live = live & !t260;
				}
				if any(&live) {
					(*x3)[0] = bsl_w(live, x6, (*x3)[0]);
					(*x3)[1] = bsl_w(live, x16, (*x3)[1]);
					(*x3)[2] = bsl_w(live, x17, (*x3)[2]);
					let t262 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t262, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_bloom_clear`.
pub(super) unsafe fn i604982a30a931dde(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t4, 304);
	let t6 = id6a5a87afdb46d2f(l, lid0, live, t5);
	let t7 = iota(x3);
	let t8 = i90030c83b6b4079c(l, lid0, live, x1, t2, t6, t7);
	let t9 = splat64(0u64);
	let t10 = words2(t8);
	stj_u64(live, t9, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
}

/// `kill_rank`.
pub(super) unsafe fn i60602e4611bc1d82(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `consolidate_places_inner`.
pub(super) unsafe fn i6074909417a21f33(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = ib168dc9bf30b59ac(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i8d95ab4040a03559(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			ie1a7e3ac719fe62c(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = ib168dc9bf30b59ac(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			icb6c87a6c5c4c942(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = ib168dc9bf30b59ac(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ib168dc9bf30b59ac(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i5c274b2f7fc19dc8(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `delta_guard_inner`.
pub(super) unsafe fn i609859dd303f75a6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut x4 = Z4;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			let t4: R<4>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t4 = regs4(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 8] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = cne_r(t16, t1);
				let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19 = ceq_r(t17, t18);
				let t20 = t19 & live;
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `pcol_whole`.
pub(super) unsafe fn i60f50eb3de826f5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i61236e0dd72aa90f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i615bbdcd81715c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `po_qmul`.
pub(super) unsafe fn i616d0a8b86b7a04e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = ge64(splat64(4294967295u64), x0);
	let t1 = ge64(splat64(4294967295u64), x1);
	let t2 = t0 & t1;
	let t3 = live & t2;
	{
		let t4 = x0 * x1;
		let t5 = shr64(t4, 16u64 as u32);
		res = bsl_w(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = ge64(x0, x1);
		let mut t7 = Z4;
		let t8 = live & t6;
		let t9 = live & !t6;
		{
			t7 = bsl_w(t8, x0, t7);
		}
		{
			t7 = bsl_w(t9, x1, t7);
		}
		x2 = t7;
		let t10 = ge64(x0, x1);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			t11 = bsl_w(t12, x1, t11);
		}
		{
			t11 = bsl_w(t13, x0, t11);
		}
		x3 = t11;
		let t14 = shr64(x2, 16u64 as u32);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words4(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
				let t22: u64 = t21;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t15 = regs4(t19);
		} else {
			t15 = i2854e9782280abb1(l, lid0, live, t14, x3);
		}
		res = bsl_w(live, t15, res);
		live = live & !live;
	}
	res
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
pub(super) unsafe fn i6174a72d52e355fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i61a5d1b31219d3e9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i05e206807addc872(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i05e206807addc872(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `state_live`.
pub(super) unsafe fn i61af8727c4f7cec6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8f21f7a4087aa8cf(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `wave_semi_write_items_n`.
#[inline]
pub(super) unsafe fn i61be20f1050b4d30(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_key_hash`.
pub(super) unsafe fn i61f6438d28732ad7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = words2(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = words4(x5);
				let mut x5_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x3);
				t8[j] = x3_j as u32;
				x3 = regs2(t8);
				let mut t9 = words4(x5);
				t9[j] = x5_j as u32;
				t9[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11 = clt_r(t10, x2);
		t1 = t1 & t11;
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<2> = lo(x5);
		let t15 = x3 ^ t14;
		let t16 = splat(2246822519u32);
		let t17 = t15 * t16;
		x3 = bsl_r(t1, t17, x3);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<2> = lo(t18);
		let t20 = x3 ^ t19;
		let t21 = splat(3266489917u32);
		let t22 = t20 * t21;
		x3 = bsl_r(t1, t22, x3);
		let t23 = t1 & live;
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t25;
	return res;
}

