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

/// `wv_run_bucket`.
pub(super) unsafe fn i5d82f49b7594525d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = ieccc6b7dd625f759(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_bound`.
pub(super) unsafe fn i5d942ab3ba6d69bf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z2; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x2, t4);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ief9a5e5d927dcf60(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = t12 - t14;
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = bsl_r(t3, t16, x2);
		let t17 = words2(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18 = ceq_r(x5, t0);
		let t19 = t3 & t18;
		if any(&t19) {
			t6 = t6 | t19;
		}
		let t20: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23 = tst_r(t22, t22);
			let t24 = t20 & t23;
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27 = cne_r(t26, t0);
				let mut t28 = Z4;
				let t29 = t24 & t27;
				let t30 = t24 & !t27;
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<2>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = regs2(t35);
					} else {
						let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = icf0024cbfeca44f8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44 = t43 * t33;
					let t45 = splat(648u32);
					let t46 = t45 + t44;
					let t47: R<2> = lo(t46);
					let t48 = t32 + cat_w(t47, Z2);
					let t49 = lda_u64(t48, t29);
					t28 = bsl_w(t29, t49, t28);
				}
				{
					let t50 = splat64(0u64);
					t28 = bsl_w(t30, t50, t28);
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52 = t24 & t51;
				if any(&t52) {
					let t53 = x1 + x5;
					x1 = bsl_r(t52, t53, x1);
					t6 = t6 | t52;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t24[r], live[r]), t6[r])));
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<4>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = words4(x6);
						let t61 = words2(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = regs4(t62);
					} else {
						t58 = ib9319917d47ffa77(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<4>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = regs4(t70);
					} else {
						let t74: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t75: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i67f0783701390ef3(l, lid0, t54, t78, 0u32);
					}
					let t79: R<2>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = words4(t68);
						let t82 = words2(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = regs2(t83);
					} else {
						t79 = i6d69a71eb8b38c81(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87 = t86 * t79;
					let t88: R<2> = lo(t87);
					let t89 = x6 + cat_w(t88, Z2);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92 = cne_r(x9, t0);
						t91 = t91 & t92;
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95 = t94 + x9;
						let t96 = splat(1u32);
						let t97 = t95 - t96;
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = ic7cfba02c40bfdae(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107 = ceq_r(t105, t106);
						let t108 = t91 & t107;
						{
							let t109 = x1;
							x1 = x1 - t108;
						}
						let t110 = t91 & live;
						if any(&t110) {
							let t111 = ix_on(t110, t10);
							let t112 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t111, 80);
							let t113 = x9 - t96;
							let t114 = t86 * t113;
							let t115: R<2> = lo(t114);
							let t116 = x8 + cat_w(t115, Z2);
							let t117 = t112 + t116;
							let t118 = lda_u32(t117, t110);
							x9 = bsl_r(t110, t118, x9);
						}
					}
					t6 = t6 | t54;
				}
			}
			let t119: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t6[r])));
			if any(&t119) {
				let t120 = ix_on(t119, t1);
				let t121 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t120, 200);
				let t122 = cne_r(t121, t0);
				let t123 = t119 & t122;
				let mut t124: R<2> = t122;
				if any(&t123) {
					let t125: R<2>;
					let t126 = bits(&t123);
					if t126.count_ones() <= 2 {
						let t127 = words2(x4);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t127[j]);
							t128[j] = if t130 { u32::MAX } else { 0 };
						}
						t125 = regs2(t128);
					} else {
						let t131: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t132: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t133 = cat_w(lo(t131), lo(t132));
						let t134 = splat64(x0b as usize as u64) + t133;
						let t135 = cat_w(lo(t134), hi(t134));
						t125 = i6889341d54229121(l, lid0, t123, t135, x4);
					}
					let t136 = !t125;
					t124 = bsl_r(t123, t136, t124);
				}
				let t137 = t119 & t124;
				if any(&t137) {
					t6 = t6 | t137;
				}
				let t138: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t119[r], live[r]), t6[r])));
				if any(&t138) {
					let t139: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
					let t140: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
					let t141 = cat_w(lo(t139), lo(t140));
					let t142 = splat64(x0b as usize as u64) + t141;
					let t143 = cat_w(lo(t142), hi(t142));
					let t144 = ib5fb2dcd880d4d0b(l, lid0, t138, t143, t9.as_ptr() as *const u8, 0u32);
					let t145 = t138 & t144;
					if any(&t145) {
						let t146 = ix_on(t145, t1);
						let t147 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t146, 200);
						let t148 = ix_on(t145, t1);
						let t149 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t148, 200);
						let t150 = t147 - t149;
						let t151 = x1 + t150;
						x1 = bsl_r(t145, t151, x1);
						t6 = t6 | t145;
					}
					let t152: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t138[r], live[r]), t6[r])));
					if any(&t152) {
						let t153 = ix_on(t152, t1);
						let t154 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t153, 200);
						let t155 = ceq_r(t154, t0);
						let t156 = t152 & t155;
						if any(&t156) {
							let t157 = x1 + x5;
							x1 = bsl_r(t156, t157, x1);
							t6 = t6 | t156;
						}
						let t158: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t152[r], live[r]), t6[r])));
						if any(&t158) {
							x10 = t0;
							let mut t159 = t158;
							loop {
								let t160 = ix_on(t159, t1);
								let t161 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t160, 200);
								let t162 = clt_r(x10, t161);
								let t163 = ix_on(t159, t10);
								let t164 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t163, 80);
								let t165 = clt_r(x10, t164);
								let t166 = t162 & t165;
								let t167 = t159 & t166;
								let mut t168: R<2> = t166;
								if any(&t167) {
									let t169 = ix_on(t167, t10);
									let t170 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t169, 80);
									let t171: R<2> = lo(x10);
									let t172 = t170 + cat_w(t171, Z2);
									let t173 = lda_u8(t172, t167);
									let t174: R<2>;
									let t175 = bits(&t167);
									if t175.count_ones() <= 2 {
										let t176 = words2(x10);
										let mut t177 = [0u32; 8];
										let mut t178 = t175;
										while t178 != 0 {
											let j = t178.trailing_zeros() as usize;
											t178 &= t178 - 1;
											let t179 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t176[j]);
											t177[j] = t179;
										}
										t174 = regs2(t177);
									} else {
										let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t182 = cat_w(lo(t180), lo(t181));
										let t183 = splat64(x0b as usize as u64) + t182;
										let t184 = cat_w(lo(t183), hi(t183));
										t174 = icf0024cbfeca44f8(l, lid0, t167, t184, x10);
									}
									let t185 = ceq_r(t173, t174);
									t168 = bsl_r(t167, t185, t168);
								}
								t159 = t159 & t168;
								if !any(&t159) { break; }
								let t186 = x10;
								x10 = x10 - t159;
							}
							let t187 = ix_on(t158, t1);
							let t188 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t187, 200);
							let t189 = ceq_r(x10, t188);
							let t190 = t158 & t189;
							if any(&t190) {
								let t191 = ix_on(t190, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t191, 80);
								let t192 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t192, 80);
								let mut t193 = t190;
								loop {
									let t194 = clt_r(x11, x12);
									t193 = t193 & t194;
									if !any(&t193) { break; }
									let t195 = x11 + x12;
									x13 = R(core::array::from_fn(|r| vshlq_u32(t195[r], vdupq_n_s32(-1))));
									let t196: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t197: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t198 = cat_w(lo(t196), lo(t197));
									let t199 = splat64(x0b as usize as u64) + t198;
									let t200 = cat_w(lo(t199), hi(t199));
									let t201 = ic7cfba02c40bfdae(l, lid0, t193, t200, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t202 = splat(0i32 as u32);
									let t203: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t201[r]), vreinterpretq_s32_u32(t202[r]))));
									let t204 = t193 & t203;
									{
										let t205 = splat(1u32);
										let t206 = x13 + t205;
										x11 = bsl_r(t204, t206, x11);
									}
									let t207 = t193 & !t203;
									{
										x12 = bsl_r(t207, x13, x12);
									}
								}
								x14 = x11;
								let t208 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t208, 80);
								let mut t209 = t190;
								loop {
									let t210 = clt_r(x11, x12);
									t209 = t209 & t210;
									if !any(&t209) { break; }
									let t211 = x11 + x12;
									x15 = R(core::array::from_fn(|r| vshlq_u32(t211[r], vdupq_n_s32(-1))));
									let t212: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t213: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t214 = cat_w(lo(t212), lo(t213));
									let t215 = splat64(x0b as usize as u64) + t214;
									let t216 = cat_w(lo(t215), hi(t215));
									let t217 = ic7cfba02c40bfdae(l, lid0, t209, t216, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t218 = splat(0i32 as u32);
									let t219: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t217[r]), vreinterpretq_s32_u32(t218[r]))));
									let t220 = t209 & t219;
									{
										let t221 = splat(1u32);
										let t222 = x15 + t221;
										x11 = bsl_r(t220, t222, x11);
									}
									let t223 = t209 & !t219;
									{
										x12 = bsl_r(t223, x15, x12);
									}
								}
								let t224 = x11 - x14;
								let t225 = x1 + t224;
								x1 = bsl_r(t190, t225, x1);
								t6 = t6 | t190;
							}
							let t226: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t6[r])));
							if any(&t226) {
								x16 = t4;
								x17 = 0u32;
								let t227: R<2>;
								let t228 = bits(&t226);
								if t228.count_ones() <= 2 {
									let mut t229 = [0u32; 8];
									let mut t230 = t228;
									while t230 != 0 {
										let j = t230.trailing_zeros() as usize;
										t230 &= t230 - 1;
										let t231: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t232 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t231);
										t229[j] = t232;
									}
									t227 = regs2(t229);
								} else {
									t227 = if0d8b5b59f0be40f(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t227;
								let mut t233 = t226;
								loop {
									let t234 = splat(x17);
									let t235 = clt_r(t234, x18);
									let t236 = ceq_r(x16, t4);
									let t237 = t235 & t236;
									t233 = t233 & t237;
									if !any(&t233) { break; }
									let mut t238 = Z2;
									let t239: R<4>;
									let t240 = bits(&t233);
									if t240.count_ones() <= 2 {
										let mut t241 = [0u32; 16];
										let mut t242 = t240;
										while t242 != 0 {
											let j = t242.trailing_zeros() as usize;
											t242 &= t242 - 1;
											let t243: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t244 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t243, x17);
											let t245: u64 = t244 as usize as u64;
											t241[j] = t245 as u32;
											t241[8 + j] = (t245 >> 32) as u32;
										}
										t239 = regs4(t241);
									} else {
										t239 = ia40b53429d39a233(l, lid0, t233, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t239;
									let t246 = addrs_w(x19, t233);
									let t247 = x19 + splat64(4u64);
									let t248: [usize; 8] = core::array::from_fn(|j| t246[j].wrapping_add(4u64 as u64 as usize));
									let t249 = ldj_u32(|j| (t248[j] as *const u8) as *const u8);
									let t250 = splat(2u32);
									let t251 = ceq_r(t249, t250);
									let t252 = x19 + splat64(0u64);
									let t253: [usize; 8] = core::array::from_fn(|j| t246[j].wrapping_add(0u64 as u64 as usize));
									let t254 = ldj_u32(|j| (t253[j] as *const u8) as *const u8);
									let t255 = ix_on(t233, t1);
									let t256 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t255, 200);
									let t257 = cge_r(t254, t256);
									x20 = t251 & t257;
									x21 = 0u32;
									let mut t258 = t233;
									loop {
										let t259 = ix_on(t258, t1);
										let t260 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t259, 200);
										let t261 = splat(x21);
										let t262 = clt_r(t261, t260);
										let t263 = t262 & x20;
										t258 = t258 & t263;
										if !any(&t258) { break; }
										let t264: R<2>;
										let t265 = bits(&t258);
										if t265.count_ones() <= 2 {
											let t266 = words4(x19);
											let mut t267 = [0u32; 8];
											let mut t268 = t265;
											while t268 != 0 {
												let j = t268.trailing_zeros() as usize;
												t268 &= t268 - 1;
												let t269 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t266[8 + j] as u64) << 32 | t266[j] as u64) as usize as *const u8, x21);
												t267[j] = t269;
											}
											t264 = regs2(t267);
										} else {
											let t270 = splat(x21);
											t264 = ifb0d6a70d95b3f3a(l, lid0, t258, x19, t270);
										}
										let t271: R<2>;
										let t272 = bits(&t258);
										if t272.count_ones() <= 2 {
											let mut t273 = [0u32; 8];
											let mut t274 = t272;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t273[j] = t275;
											}
											t271 = regs2(t273);
										} else {
											let t276: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t277: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t278 = cat_w(lo(t276), lo(t277));
											let t279 = splat64(x0b as usize as u64) + t278;
											let t280 = cat_w(lo(t279), hi(t279));
											let t281 = splat(x21);
											t271 = icf0024cbfeca44f8(l, lid0, t258, t280, t281);
										}
										let t282 = ceq_r(t264, t271);
										x20 = bsl_r(t258, t282, x20);
										let t283 = t258 & live;
										let t284 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t285 = !x20;
									let t286 = t233 & t285;
									if any(&t286) {
										t238 = t238 | t286;
									}
									let t287: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t233[r], live[r]), t238[r])));
									if any(&t287) {
										let t288: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t289: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t290 = cat_w(lo(t288), lo(t289));
										let t291 = splat64(x0b as usize as u64) + t290;
										let t292 = cat_w(lo(t291), hi(t291));
										i99c1e613c9cca619(l, lid0, t287, t292, x19);
										let t293 = ix_on(t287, t1);
										let t294 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t293, 200);
										let t295 = ix_on(t287, t1);
										let t296 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t295, 200);
										let t297 = t294 - t296;
										x16 = bsl_r(t287, t297, x16);
									}
									let t298 = t233 & live;
									let t299 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t300 = ceq_r(x16, t4);
								let t301 = ix_on(t226, t1);
								let t302 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t301, 200);
								let t303 = splat(1u32);
								let t304 = ceq_r(t302, t303);
								let t305 = t300 & t304;
								let t306 = ix_on(t226, t10);
								let t307 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t306, 80);
								let t308 = ne64(t307, splat64(0u64));
								let t309 = t305 & t308;
								let t310 = ix_on(t226, t10);
								let t311 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t310, 80);
								let t312 = splat(2u32);
								let t313 = cne_r(t311, t312);
								let t314 = t309 & t313;
								let t315 = t226 & t314;
								if any(&t315) {
									let t316 = ix_on(t315, t10);
									let t317 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t316, 80);
									let t318: R<2>;
									let t319 = bits(&t315);
									if t319.count_ones() <= 2 {
										let mut t320 = [0u32; 8];
										let mut t321 = t319;
										while t321 != 0 {
											let j = t321.trailing_zeros() as usize;
											t321 &= t321 - 1;
											let t322 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t320[j] = t322;
										}
										t318 = regs2(t320);
									} else {
										let t323: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t324: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t325 = cat_w(lo(t323), lo(t324));
										let t326 = splat64(x0b as usize as u64) + t325;
										let t327 = cat_w(lo(t326), hi(t326));
										t318 = icf0024cbfeca44f8(l, lid0, t315, t327, t0);
									}
									let t328: R<4>;
									let t329 = bits(&t315);
									if t329.count_ones() <= 2 {
										let t330 = words4(t317);
										let t331 = words2(t318);
										let mut t332 = [0u32; 16];
										let mut t333 = t329;
										while t333 != 0 {
											let j = t333.trailing_zeros() as usize;
											t333 &= t333 - 1;
											let t334 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t330[8 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
											let t335: u64 = t334 as usize as u64;
											t332[j] = t335 as u32;
											t332[8 + j] = (t335 >> 32) as u32;
										}
										t328 = regs4(t332);
									} else {
										t328 = i36d67f34075042e9(l, lid0, t315, t317, t318);
									}
									x22 = t328;
									let t336 = addrs_w(x22, t315);
									let t337 = ne64(x22, splat64(0u64));
									let t338 = t315 & t337;
									if any(&t338) {
										let t339: R<4>;
										let t340 = bits(&t338);
										if t340.count_ones() <= 2 {
											let mut t341 = [0u32; 16];
											let mut t342 = t340;
											while t342 != 0 {
												let j = t342.trailing_zeros() as usize;
												t342 &= t342 - 1;
												let t343 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t344: u64 = t343 as u64;
												t341[j] = t344 as u32;
												t341[8 + j] = (t344 >> 32) as u32;
											}
											t339 = regs4(t341);
										} else {
											let t345: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t346: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t347 = cat_w(lo(t345), lo(t346));
											let t348 = splat64(x0b as usize as u64) + t347;
											let t349 = cat_w(lo(t348), hi(t348));
											t339 = i67f0783701390ef3(l, lid0, t338, t349, 0u32);
										}
										let t350 = i581794477f5ef7a3(l, lid0, t338, x22, t339);
										let t351 = ix_on(t338, t10);
										let t352 = ld_u32((t350.as_ptr() as *const u8) as *const u8, t351, 8);
										x23_0 = bsl_r(t338, t352, x23_0);
										let t353 = ix_on(t338, t10);
										let t354 = ld_u32((t350.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
										x23_4 = bsl_r(t338, t354, x23_4);
										let t355 = x23_4 - x23_0;
										x16 = bsl_r(t338, t355, x16);
									}
								}
								x24 = 0u32;
								let t356: R<2>;
								let t357 = bits(&t226);
								if t357.count_ones() <= 2 {
									let mut t358 = [0u32; 8];
									let mut t359 = t357;
									while t359 != 0 {
										let j = t359.trailing_zeros() as usize;
										t359 &= t359 - 1;
										let t360: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t361 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t360);
										t358[j] = t361;
									}
									t356 = regs2(t358);
								} else {
									t356 = if0d8b5b59f0be40f(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t356;
								let mut t362 = t226;
								loop {
									let t363 = splat(x24);
									let t364 = clt_r(t363, x25);
									let t365 = ceq_r(x16, t4);
									let t366 = t364 & t365;
									t362 = t362 & t366;
									if !any(&t362) { break; }
									let mut t367 = Z2;
									let t368: R<4>;
									let t369 = bits(&t362);
									if t369.count_ones() <= 2 {
										let mut t370 = [0u32; 16];
										let mut t371 = t369;
										while t371 != 0 {
											let j = t371.trailing_zeros() as usize;
											t371 &= t371 - 1;
											let t372: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t373 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t372, x24);
											let t374: u64 = t373 as usize as u64;
											t370[j] = t374 as u32;
											t370[8 + j] = (t374 >> 32) as u32;
										}
										t368 = regs4(t370);
									} else {
										t368 = ia40b53429d39a233(l, lid0, t362, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t368;
									let t375 = addrs_w(x26, t362);
									let t376 = x26 + splat64(4u64);
									let t377: [usize; 8] = core::array::from_fn(|j| t375[j].wrapping_add(4u64 as u64 as usize));
									let t378 = ldj_u32(|j| (t377[j] as *const u8) as *const u8);
									let t379 = ceq_r(t378, t0);
									let t380 = x26 + splat64(0u64);
									let t381: [usize; 8] = core::array::from_fn(|j| t375[j].wrapping_add(0u64 as u64 as usize));
									let t382 = ldj_u32(|j| (t381[j] as *const u8) as *const u8);
									let t383 = ix_on(t362, t1);
									let t384 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t383, 200);
									let t385 = ceq_r(t382, t384);
									x27 = t379 & t385;
									x28 = 0u32;
									let mut t386 = t362;
									loop {
										let t387 = ix_on(t386, t1);
										let t388 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t387, 200);
										let t389 = splat(x28);
										let t390 = clt_r(t389, t388);
										let t391 = t390 & x27;
										t386 = t386 & t391;
										if !any(&t386) { break; }
										let t392: R<2>;
										let t393 = bits(&t386);
										if t393.count_ones() <= 2 {
											let t394 = words4(x26);
											let mut t395 = [0u32; 8];
											let mut t396 = t393;
											while t396 != 0 {
												let j = t396.trailing_zeros() as usize;
												t396 &= t396 - 1;
												let t397 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t394[8 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8, x28);
												t395[j] = t397;
											}
											t392 = regs2(t395);
										} else {
											let t398 = splat(x28);
											t392 = ifb0d6a70d95b3f3a(l, lid0, t386, x26, t398);
										}
										let t399: R<2>;
										let t400 = bits(&t386);
										if t400.count_ones() <= 2 {
											let mut t401 = [0u32; 8];
											let mut t402 = t400;
											while t402 != 0 {
												let j = t402.trailing_zeros() as usize;
												t402 &= t402 - 1;
												let t403 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t401[j] = t403;
											}
											t399 = regs2(t401);
										} else {
											let t404: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t405: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t406 = cat_w(lo(t404), lo(t405));
											let t407 = splat64(x0b as usize as u64) + t406;
											let t408 = cat_w(lo(t407), hi(t407));
											let t409 = splat(x28);
											t399 = icf0024cbfeca44f8(l, lid0, t386, t408, t409);
										}
										let t410 = ceq_r(t392, t399);
										x27 = bsl_r(t386, t410, x27);
										let t411 = t386 & live;
										let t412 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t413 = !x27;
									let t414 = t362 & t413;
									if any(&t414) {
										t367 = t367 | t414;
									}
									let t415: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t362[r], live[r]), t367[r])));
									if any(&t415) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t416 = t415;
										loop {
											let t417 = ix_on(t416, t1);
											let t418 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t417, 200);
											let t419 = splat(x30);
											let t420 = clt_r(t419, t418);
											t416 = t416 & t420;
											if !any(&t416) { break; }
											let t421 = ix_on(t416, t10);
											let t422 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t421, 80);
											let t423: R<4>;
											let t424 = bits(&t416);
											if t424.count_ones() <= 2 {
												let mut t425 = [0u32; 16];
												let mut t426 = t424;
												while t426 != 0 {
													let j = t426.trailing_zeros() as usize;
													t426 &= t426 - 1;
													let t427 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t428: u64 = t427 as u64;
													t425[j] = t428 as u32;
													t425[8 + j] = (t428 >> 32) as u32;
												}
												t423 = regs4(t425);
											} else {
												let t429: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
												let t430: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
												let t431 = cat_w(lo(t429), lo(t430));
												let t432 = splat64(x0b as usize as u64) + t431;
												let t433 = cat_w(lo(t432), hi(t432));
												t423 = i67f0783701390ef3(l, lid0, t416, t433, x30);
											}
											let t434: R<4>;
											let t435 = bits(&t416);
											if t435.count_ones() <= 2 {
												let t436 = words4(t422);
												let t437 = words4(x29);
												let t438 = words4(t423);
												let mut t439 = [0u32; 16];
												let mut t440 = t435;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t436[8 + j] as u64) << 32 | t436[j] as u64) as usize as *const u8, 0u32, (t437[8 + j] as u64) << 32 | t437[j] as u64, (t438[8 + j] as u64) << 32 | t438[j] as u64);
													let t442: u64 = t441;
													t439[j] = t442 as u32;
													t439[8 + j] = (t442 >> 32) as u32;
												}
												t434 = regs4(t439);
											} else {
												t434 = icc0936314fd6ce59(l, lid0, t416, t422, 0u32, x29, t423);
											}
											x29 = bsl_w(t416, t434, x29);
											let t443 = t416 & live;
											let t444 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t445 = ix_on(t415, t10);
										let t446 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t445, 80);
										let t447: R<4>;
										let t448 = bits(&t415);
										if t448.count_ones() <= 2 {
											let t449 = words4(t446);
											let t450 = words4(x29);
											let mut t451 = [0u32; 16];
											let mut t452 = t448;
											while t452 != 0 {
												let j = t452.trailing_zeros() as usize;
												t452 &= t452 - 1;
												let t453 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t449[8 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, x24, (t450[8 + j] as u64) << 32 | t450[j] as u64);
												let t454: u64 = t453;
												t451[j] = t454 as u32;
												t451[8 + j] = (t454 >> 32) as u32;
											}
											t447 = regs4(t451);
										} else {
											t447 = i121ee0d20bc50bf1(l, lid0, t415, t446, 0u32, x24, x29);
										}
										let t455: R<2> = lo(t447);
										x16 = bsl_r(t415, t455, x16);
									}
									let t456 = t362 & live;
									let t457 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t458 = ceq_r(x16, t4);
								let mut t459 = Z2;
								let t460 = t226 & t458;
								let t461 = t226 & !t458;
								{
									t459 = bsl_r(t460, x5, t459);
								}
								{
									t459 = bsl_r(t461, x16, t459);
								}
								let t462 = x1 + t459;
								x1 = bsl_r(t226, t462, x1);
							}
						}
					}
				}
			}
		}
		let t463 = t3 & live;
	}
	res = x1;
	return res;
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

/// `wv_run_key`.
pub(super) unsafe fn i5dc24e3f431e0902(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x4 = ife986f66a3317ca9(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14 = clt_r(t13, t6);
		let t15 = t14 & x5;
		t3 = t3 & t15;
		if !any(&t3) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = t3 & t20;
		if any(&t21) {
			let t22: R<4>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x2);
				let t25 = words2(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				let t30 = splat(x6);
				t22 = i1c5ec8f209decd30(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<2>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = words2(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i810d499c41928af9(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat(x6);
				t31 = ia1359a0fdae0f49b(l, lid0, t21, x1, t37);
			}
			let t38 = ieccc6b7dd625f759(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = bsl_r(t21, t39, x5);
		}
		let t40 = t3 & live;
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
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

/// `ch_measure`.
pub(super) unsafe fn i5e90ab8ef0454c44(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19] = [Z2; 12];
	let [mut x4, mut x5, mut x13, mut x14] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
	let t0 = Z2;
	let t1 = words2(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4 = words2(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6 = x3 + t5;
	let t7 = words2(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9 = x3 + t8;
	let t10 = words2(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(t11, t12);
	let t14 = live & t13;
	{
		live = live & !t14;
	}
	if any(&live) {
		let t15 = splat64(a0 as usize as u64);
		let t16 = splat(a1);
		let t17 = iota(x2);
		x4 = ib22974c45b223b2c(l, lid0, live, t15, t16, t17, t0);
		let t18 = splat(1u32);
		x5 = ib22974c45b223b2c(l, lid0, live, t15, t16, t17, t18);
		x6 = i93d8a8478ebf67a5(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = i46493f3523e5f93f(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x15, t12);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x13 = i13051206617fb895(l, lid0, t20, x0, x15);
			x14 = i01879d3765351561(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = id999b2ba73945767(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = x8 - t20;
			let t24 = x9 + x16;
			x9 = bsl_r(t20, t24, x9);
			let t25 = splat(16u32);
			let t26 = cgt_r(x16, t25);
			let t27 = ceq_r(x11, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x11 = bsl_r(t29, t30, x11);
			}
			let t31 = splat(a2);
			let t32 = ib22974c45b223b2c(l, lid0, t20, t15, t31, x15, t2);
			let t33: R<4>;
			let t34 = bits(&t20);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t33 = regs4(t35);
			} else {
				let t39 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 23u32);
				t33 = splat64(t39 as u64);
			}
			let t40 = eq64(t32, t33);
			let t41 = t20 & t40;
			if any(&t41) {
				t22 = t22 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t42) {
				let t43 = x12;
				x12 = x12 - t42;
				let t44 = splat(5u32);
				let t45 = ib22974c45b223b2c(l, lid0, t42, t15, t31, x15, t44);
				let t46: R<2>;
				let t47 = bits(&t42);
				if t47.count_ones() <= 2 {
					let t48 = words4(t45);
					let t49 = words2(x16);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					t46 = ia7d0f0f6849ad5f8(l, lid0, t42, x1, t45, x16);
				}
				x17 = t46;
				let t53 = ceq_r(x17, t12);
				let t54 = t42 & t53;
				{
					let t55 = x10;
					x10 = x10 - t54;
				}
				let t56 = t42 & !t53;
				{
					let t57 = !x6;
					let t58 = splat(6u32);
					let t59 = cne_r(x17, t58);
					let t60 = t57 & t59;
					let t61 = ceq_r(x11, t0);
					let t62 = t60 & t61;
					let t63 = t56 & t62;
					{
						let t64 = splat(3u32);
						x11 = bsl_r(t63, t64, x11);
					}
				}
			}
			let t65 = t20 & live;
			let t66 = i46493f3523e5f93f(l, lid0, t65, x0, x4, x5, x7, x13, x14);
			x15 = bsl_r(t65, t66, x15);
		}
		let t67 = splat64(((-1i32) as i64) as u64);
		let t68 = splat64(((-1i32) as i64) as u64);
		x18 = id999b2ba73945767(l, lid0, live, x0, x4, x5, t67, t68);
		let t69 = splat(64u32);
		let t70 = cgt_r(x8, t69);
		let t71 = live & t70;
		{
			x11 = bsl_r(t71, t18, x11);
		}
		let t72 = live & !t70;
		{
			let t73 = splat(16u32);
			let t74 = cgt_r(x18, t73);
			let t75 = ceq_r(x11, t0);
			let t76 = t74 & t75;
			let t77 = t72 & t76;
			{
				let t78 = splat(2u32);
				x11 = bsl_r(t77, t78, x11);
			}
		}
		let t79 = cne_r(x11, t0);
		let t80 = live & t79;
		if any(&t80) {
			let t81 = x3 + t8;
			let t82 = words2(t81);
			stj_u32(t80, x11, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
			live = live & !t80;
		}
		if any(&live) {
			let mut t83 = Z2;
			let t84 = live & x6;
			let t85 = live & !x6;
			{
				t83 = bsl_r(t84, t0, t83);
			}
			{
				t83 = bsl_r(t85, t18, t83);
			}
			x19 = t83;
			let t86 = x8 + x19;
			let t87 = t86 + t18;
			let t88 = t5 * t87;
			let t89 = t8 + t88;
			let t90 = x9 + x18;
			let t91 = t2 * t90;
			let t92 = t89 + t91;
			let t93 = words2(x3);
			stj_u32(live, t92, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
			let mut t94 = Z2;
			let t95 = live & x6;
			let t96 = live & !x6;
			{
				t94 = bsl_r(t95, t18, t94);
			}
			{
				let t97 = splat(2u32);
				let t98 = t97 + x12;
				t94 = bsl_r(t96, t98, t94);
			}
			let t99 = x3 + t2;
			let t100 = words2(t99);
			stj_u32(live, t94, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101 = x8 + x19;
			let t102: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t103 = t101 | t102;
			let t104 = x3 + t5;
			let t105 = words2(t104);
			stj_u32(live, t103, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		}
	}
}

/// `wv_rfits`.
pub(super) unsafe fn i5e95b3f5e5c5ee8b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 88);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x4);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 88);
		let t22: R<2> = lo(x5);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28: R<4>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = regs4(t32);
			} else {
				let t36 = splat(x4);
				t28 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 88);
			let t39 = splat(4u32);
			let t40 = x5 + t39;
			let t41: R<2> = lo(t40);
			let t42 = t38 + cat_w(t41, Z2);
			let t43 = lda_u32(t42, t27);
			let t44: R<2> = R(core::array::from_fn(|r| vshlq_u32(t43[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t45 = splat(255u32);
			let t46 = t44 & t45;
			let t47: R<4>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = words4(x2);
				let t50 = words2(x3);
				let t51 = words2(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = regs4(t52);
			} else {
				t47 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57 = t27 & t56;
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t57, t58, res);
				live = live & !t57;
			}
		}
		let t59 = t0 & !t26;
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 88);
			let t62: R<2>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = regs2(t66);
			} else {
				t62 = i6fc59f1b4ef46230(l, lid0, t59, t61, x5);
			}
			let t69 = t59 & t62;
			let mut t70: R<2> = t62;
			if any(&t69) {
				let t71: R<4>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = words4(x2);
					let t74 = words2(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = regs4(t75);
				} else {
					let t79 = splat(x4);
					t71 = i1c5ec8f209decd30(l, lid0, t69, x2, x3, t79);
				}
				let t80 = ieccc6b7dd625f759(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = bsl_r(t69, t81, t70);
			}
			let t82 = t59 & t70;
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t82, t83, res);
				live = live & !t82;
			}
		}
		let t84 = t0 & live;
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t86, res);
		live = live & !live;
	}
	res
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

