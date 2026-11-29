//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_walk`.
pub(super) unsafe fn ia2d4d49b961cd3e4(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x8, mut x14] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iacf8c284cac246d7(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z2;
		x6 = t8;
		x7 = ic2a091f93934a422(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = iaab6fcae240f99c6(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z2;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = i50896507fcba47ff(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i15f01c7f5d5558a0(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i15f01c7f5d5558a0(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i4a8308c55129b39a(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words2(live);
							for j in 0..8 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words2(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), Z2);
							let t47 = words2(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words2(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: R<2> = R(core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24))));
							let t50: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24))));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t51;
							let t53 = cat_w(lo(t52), hi(t52));
							i3838b31b60c40d3d(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(0i32 != 0) { break; }
						}
						x11 = i15f01c7f5d5558a0(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = live & t54;
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((-1i32) as i64) as u64);
								x12 = i8fe396a71cb6420d(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = t56 & t58;
								{
									res = bsl_r(t59, x12, res);
									live = live & !t59;
								}
								t56 = t56 & live;
								if any(&t56) {
									let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t56 = t56 & t60;
								}
								if !any(&t56) { break; }
							}
						}
						if any(&live) {
							x13 = i15f01c7f5d5558a0(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = live & t61;
							{
								res = bsl_r(t62, t7, res);
								live = live & !t62;
							}
							if any(&live) {
								let t63 = iacf8c284cac246d7(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = live & t65;
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = live & !t67;
										t67 = t67 & live;
										if any(&t67) {
											let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t67 = t67 & t69;
										}
										if !any(&t67) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = ic2a091f93934a422(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										let t71 = cne_r(x15, t7);
										t70 = t70 & t71;
										if !any(&t70) { break; }
										let mut t72 = Z2;
										let t73 = ibe6ca28b0cfb84b5(l, lid0, t70, &mut (*x0), x15);
										let t74 = !t73;
										let t75 = t70 & t74;
										if any(&t75) {
											t72 = t72 | t75;
										}
										let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r])));
										if any(&t76) {
											x16 = iacf8c284cac246d7(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = t76 & t78;
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = id240e9518b648e22(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = t80 & t82;
													{
														res = bsl_r(t83, x17, res);
														live = live & !t83;
													}
													t80 = t80 & live;
													if any(&t80) {
														let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t80 = t80 & t84;
													}
													if !any(&t80) { break; }
												}
											}
											let t85 = t76 & !t78;
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = t85 & t87;
												if any(&t88) {
													x18 = i15f01c7f5d5558a0(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = t88 & t89;
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = live & !t91;
															t91 = t91 & live;
															if any(&t91) {
																let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t91 = t91 & t93;
															}
															if !any(&t91) { break; }
														}
													}
													let t94: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r])));
													if any(&t94) {
														let t95 = iacf8c284cac246d7(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = t94 & t96;
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = live & !t98;
																t98 = t98 & live;
																if any(&t98) {
																	let t100 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = t98 & t100;
																}
																if !any(&t98) { break; }
															}
														}
														let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r])));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = id240e9518b648e22(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = t102 & t104;
																{
																	res = bsl_r(t105, x19, res);
																	live = live & !t105;
																}
																t102 = t102 & live;
																if any(&t102) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t102 = t102 & t106;
																}
																if !any(&t102) { break; }
															}
														}
													}
												}
												let t107 = t85 & !t87;
												if any(&t107) {
													let t108 = splat(27u32);
													let t109 = ceq_r(x16, t108);
													let t110 = t107 & t109;
													if any(&t110) {
														x20 = i15f01c7f5d5558a0(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = t110 & t111;
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = live & !t113;
																t113 = t113 & live;
																if any(&t113) {
																	let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t113 = t113 & t115;
																}
																if !any(&t113) { break; }
															}
														}
														let t116: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r])));
														if any(&t116) {
															loop {
																let t117 = words2(t116);
																for j in 0..8 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words2(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), Z2);
																let t121 = words2(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words2(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((-1i32) as i64) as u64);
																let t124 = words2(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words2(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = i232802f0db455027(l, lid0, t116, &mut (*x0), x20);
																let t127 = words2(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: R<2> = R(core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48))));
																let t129: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48))));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t130;
																let t132 = cat_w(lo(t131), hi(t131));
																i3838b31b60c40d3d(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																let t134 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t133 = t133 & t134;
																if !any(&t133) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i15f01c7f5d5558a0(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = t133 & t136;
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = live & !t138;
																		t138 = t138 & live;
																		if any(&t138) {
																			let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t138 = t138 & t140;
																		}
																		if !any(&t138) { break; }
																	}
																}
																let t141 = t133 & live;
																if any(&t141) {
																	loop {
																		let t142 = words2(t141);
																		for j in 0..8 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words2(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), Z2);
																		let t146 = words2(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words2(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((-1i32) as i64) as u64);
																		let t149 = words2(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64((x22 as i64) as u64);
																		let t151 = words2(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), Z2);
																		let t153 = words2(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: R<2> = R(core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48))));
																		let t155: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48))));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t156;
																		let t158 = cat_w(lo(t157), hi(t157));
																		i3838b31b60c40d3d(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = ibfdf325d803309dd(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = t159 & t160;
																		{
																			res = bsl_r(t161, x25, res);
																			live = live & !t161;
																		}
																		t159 = t159 & live;
																		if any(&t159) {
																			let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t159 = t159 & t162;
																		}
																		if !any(&t159) { break; }
																	}
																}
																let t163 = t133 & live;
																let t164 = x22;
																x22 = x22.wrapping_add(1u32);
																t133 = t133 & live;
															}
														}
													}
													let t165 = t107 & !t109;
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = live & !t166;
															t166 = t166 & live;
															if any(&t166) {
																let t168 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t166 = t166 & t168;
															}
															if !any(&t166) { break; }
														}
													}
												}
											}
											let t169: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r])));
											if any(&t169) {
												let t170 = x14 + splat64(1i64 as u64);
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = t70 & live;
										let t173 = i50896507fcba47ff(l, lid0, t172, &mut (*x0), x13, x15);
										x15 = bsl_r(t172, t173, x15);
										t70 = t70 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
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

/// `semi_row`.
pub(super) unsafe fn ia2d507df63e57995(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z2; 4];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i53473e6930dfeb65(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = ie0aca342e0e9e438(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i52a5823dee90f578(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i52a5823dee90f578(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = i0c5bef5d659de285(l, lid0, t8, t11, t12, x3, t13);
			let t15 = ia8971fb5983f376a(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z2;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = i0c5bef5d659de285(l, lid0, t25, t28, t29, x3, t30);
				let t32 = ia8971fb5983f376a(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z2;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i0c5bef5d659de285(l, lid0, live, t46, t47, x3, t48);
				x11 = ia8971fb5983f376a(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = ia8971fb5983f376a(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z2;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn ia356dbf097ee6b88(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i9bc2f81644afb5ca(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn ia3e80698c8502d14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i31b4fd6c92cb5acf(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4bb37e588b9217d(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(400u32);
	res = t4 + t3;
	return res;
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn ia5c04d85a84e32dd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i7d61fa3f58bbc676(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `rel_open`.
pub(super) unsafe fn ia6674cb8a6c5092c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>, x5: bool) -> R<2> {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = t9 * x7;
	let t15 = splat(8u32);
	x9 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = t16 * x8;
	x10 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = t19 | t20;
	let t22 = live & t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = splat(16u32.wrapping_mul(x11));
			let t28 = x9 + t27;
			let t29: R<2> = lo(t28);
			let t30 = x0 + cat_w(t29, Z2);
			let t31 = splat64(9223372036854775807i64 as u64);
			sta_u64(t30, t24, t31);
			let t32 = splat(16u32.wrapping_mul(x11));
			let t33 = x9 + t32;
			let t34 = t33 + t15;
			let t35: R<2> = lo(t34);
			let t36 = x0 + cat_w(t35, Z2);
			let t37 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			sta_u64(t36, t24, t37);
			let t38 = t24 & live;
			let t39 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			let t40 = t16 * x8;
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = t42 & live;
			if !any(&t43) { break; }
			let t44 = splat(x12);
			let t45 = x10 + t44;
			let t46: R<2> = lo(t45);
			let t47 = x0 + cat_w(t46, Z2);
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = x12.wrapping_add(8u32);
		}
		let t49 = x3 + t16;
		i50b1cfffbbf9ec63(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = x3 + t50;
		i50b1cfffbbf9ec63(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = t15 * x7;
			x13 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = live & t53;
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = live & !t54;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = t56 & t58;
					if !any(&t56) { break; }
					let t59 = splat(8u32.wrapping_mul(x14));
					let t60 = x13 + t59;
					let t61: R<2> = lo(t60);
					let t62 = x0 + cat_w(t61, Z2);
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = t56 & live;
					let t65 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = x3 + t66;
				let t68 = t15 * x6;
				i50b1cfffbbf9ec63(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_sort_items_n`.
pub(super) unsafe fn ia6aabbb579ac1698(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = i6d7f5b7bf05b9d0c(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ia6e1bb3bf0e60c4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7c2ab14f2838d3bf(l, lid0, live, x0, x1, x2);
	let t1 = ie1fd2eecdfea9726(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `merge_open_items_inner`.
pub(super) unsafe fn ia6f561919ce4574c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i4c4ae921d2e5a9dc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `scan_item`.
pub(super) unsafe fn ia759d6444a574a24(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, mut x3: R<2>) -> [[u8; 32]; 8] {
	let mut x11 = [[0u8; 56]; 8];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z2; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = x0 + splat64(24u64);
		let t4 = lda_u64(t3, t2);
		let t5 = ibef4860cc9073cb2(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 8];
		let t20 = words2(x4_0);
		let t21 = words2(x4_4);
		let t22 = words2(x4_8);
		let t23 = words2(x4_12);
		let t24 = words2(x4_16);
		let t25 = words2(x4_20);
		let t26 = words2(x4_24);
		let t27 = words2(x4_25);
		let t28 = words2(x4_28);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t26[j] != 0); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t27[j] != 0); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words2(t2);
		for j in 0..8 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x3 = x3 - x2;
		let t30 = x1 + splat64(344u64);
		x5 = lda_u32(t30, live);
		let t31 = x1 + splat64(348u64);
		x6 = lda_u32(t31, live);
		let t32 = Z2;
		let t33 = ceq_r(x3, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = t35 + x5;
			let t37 = i4184d0be8b955660(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 8];
			let t53 = words2(x4_0);
			let t54 = words2(x4_4);
			let t55 = words2(x4_8);
			let t56 = words2(x4_12);
			let t57 = words2(x4_16);
			let t58 = words2(x4_20);
			let t59 = words2(x4_24);
			let t60 = words2(x4_25);
			let t61 = words2(x4_28);
			for j in 0..8 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t59[j] != 0); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t60[j] != 0); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words2(t34);
			for j in 0..8 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = live & !t34;
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = live & t64;
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = t66 + x5;
				let t68 = t66 + x5;
				let t69 = t68 + x6;
				let t70 = i4184d0be8b955660(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 8];
				let t86 = words2(x4_0);
				let t87 = words2(x4_4);
				let t88 = words2(x4_8);
				let t89 = words2(x4_12);
				let t90 = words2(x4_16);
				let t91 = words2(x4_20);
				let t92 = words2(x4_24);
				let t93 = words2(x4_25);
				let t94 = words2(x4_28);
				for j in 0..8 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t92[j] != 0); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t93[j] != 0); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words2(t65);
				for j in 0..8 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t65;
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = x3 - t96;
				x7 = R(core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1))));
				let t98 = i353a211a8494d5a8(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = x3 - t96;
				let t100: R<2> = R(core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32))));
				let t101 = splat(4u32);
				let t102 = t101 * t100;
				let t103 = x8 + t102;
				let t104: R<2> = lo(t103);
				let t105 = x1 + cat_w(t104, Z2);
				x9 = lda_u32(t105, live);
				let t106 = x3 - t96;
				let t107: R<2> = R(core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32))));
				x10 = ceq_r(t107, t63);
				let mut t108 = Z2;
				let t109 = live & x10;
				let t110 = live & !x10;
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = x8 + t108;
				let mut t111 = Z2;
				let t112 = live & x10;
				let t113 = live & !x10;
				{
					let t114 = ceq_r(x9, t0);
					let t115: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = t116 | t118;
					let t120: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r])));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = !x4_24;
				let t122 = live & t121;
				if any(&t122) {
					let t123 = i4184d0be8b955660(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 8];
					let t138 = words2(x4_0);
					let t139 = words2(x4_4);
					let t140 = words2(x4_8);
					let t141 = words2(x4_12);
					let t142 = words2(x4_16);
					let t143 = words2(x4_20);
					let t144 = words2(x4_24);
					let t145 = words2(x4_25);
					let t146 = words2(x4_28);
					for j in 0..8 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t144[j] != 0); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t145[j] != 0); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words2(t122);
					for j in 0..8 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t122;
				}
				if any(&live) {
					let t148 = i267fe48157189c52(l, lid0, live, x0, x7);
					let t149 = words2(live);
					for j in 0..8 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = Z2;
					let t151 = live & x10;
					let t152 = live & !x10;
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = x10 | t159;
					let mut t160 = Z4;
					let t161 = live & x10;
					let t162 = live & !x10;
					{
						let t163 = iota(0u32);
						let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56))));
						let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56))));
						let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = t160 + splat64(4u64);
					x4_4 = lda_u32(t175, live);
					let t176 = t160 + splat64(8u64);
					x4_8 = lda_u32(t176, live);
					let t177 = t160 + splat64(12u64);
					x4_12 = lda_u32(t177, live);
					let t178 = t160 + splat64(16u64);
					x4_16 = lda_u32(t178, live);
					let t179 = t160 + splat64(20u64);
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 8];
					let t181 = words2(x4_0);
					let t182 = words2(x4_4);
					let t183 = words2(x4_8);
					let t184 = words2(x4_12);
					let t185 = words2(x4_16);
					let t186 = words2(x4_20);
					let t187 = words2(x4_24);
					let t188 = words2(x4_25);
					let t189 = words2(x4_28);
					for j in 0..8 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t187[j] != 0); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t188[j] != 0); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words2(live);
					for j in 0..8 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn ia7d11524b9efdcd3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i10bbd5460fca6469(l, lid0, live, t2, x1, x2);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ia7ebc32117963f47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1e49b4bcc768fa57(l, lid0, live, x0, x1, x2);
	let t1 = ie1fd2eecdfea9726(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn ia83b9cd9bce2899a(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i64061235876550ca(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = t0 + t1;
	let t3 = splat(1u32);
	let t4 = t2 - t3;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6))));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !any(&t7) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = Z4;
		let t11 = !t9;
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t18 = t16 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t14 + cat_w(t19, Z2);
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = x6 + x10_0;
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 40);
			let t31: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t32 = t30 + t31;
			let t33: R<2> = lo(t32);
			let t34 = t28 + cat_w(t33, Z2);
			sta_u64(t34, t24, t25);
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = Z2;
		let t37 = cne_r(t35, t36);
		let t38 = live & t37;
		{
			live = live & !t38;
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x5;
			let t46 = t43 + t45;
			let t47: R<2> = lo(t46);
			let t48 = t41 + cat_w(t47, Z2);
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = t51 + splat64(40u64);
			sta_u64(t52, live, x6);
		}
	}
}

/// `state_has`.
#[inline]
pub(super) unsafe fn ia8971fb5983f376a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i52d3c9152ae6165f(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `text_next`.
pub(super) unsafe fn ia89d061b1b891f53(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = iadbdb9a870973c9f(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn iaab6fcae240f99c6(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9731fee4d57ff013(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `sw_of`.
pub(super) unsafe fn iabc79fb61febd41e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> [[u8; 40]; 8] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z2; 9];
	let mut x3_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = ibcacd1d7ecc3da61(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = t2 + t3;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = t8 * x1;
	let t10 = x4 + t9;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = x5 + t6;
	let t12 = t8 * t11;
	let t13 = x4 + t12;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = iea78971b3326b1b8(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = t15 * t14;
	let t17 = x4 + t16;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = t8 * x2;
	let t19 = x4 + t18;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = t20 * x2;
	let t22 = x4 + t21;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = t20 * x2;
	let t24 = x4 + t23;
	x4 = ibcacd1d7ecc3da61(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 8];
	let t26 = words4(x3_0);
	let t27 = words2(x3_8);
	let t28 = words2(x3_12);
	let t29 = words2(x3_16);
	let t30 = words2(x3_20);
	let t31 = words2(x3_24);
	let t32 = words2(x3_28);
	let t33 = words2(x3_32);
	for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..8 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn iac9fa283c5a82b22(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn iacf8c284cac246d7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9731fee4d57ff013(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn iad53180332cbf79f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = t42 & t49;
		{
			res = bsl_r(t50, t48, res);
			live = live & !t50;
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 32);
		x6 = i3e28a35b8784092f(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = t60 & t65;
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: R<2> = lo(x5);
			let t70 = t68 + cat_w(t69, Z2);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t66 & t73;
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
			let t77 = x5 + t61;
			let t78: R<2> = lo(t77);
			let t79 = t76 + cat_w(t78, Z2);
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = t74 & t82;
			let t84 = live & t83;
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = x5 + t87;
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 32);
				x7 = ia06205cb649db67e(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = Z2;
				let t93 = t84 & t91;
				let t94 = t84 & !t91;
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 32);
					let t97 = x5 + t87;
					let t98: R<2>;
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words4(t96);
						let t101 = words2(t97);
						let t102 = words2(x7);
						let mut t103 = [0u32; 8];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs2(t103);
					} else {
						t98 = i3e28a35b8784092f(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = t109 & t111;
				let t113 = t84 & t112;
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t114 = x6 - t56;
					let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t116 = splat(65536u32);
					let t117 = t116 + t115;
					let t118 = x8 - t58;
					let t119 = t117 + t118;
					res = bsl_r(t113, t119, res);
					live = live & !t113;
				}
			}
			if any(&live) {
				let t120 = i39de85c81bc55f60(l, lid0, live, x6);
				let mut t121 = Z2;
				let t122 = live & t120;
				let t123 = live & !t120;
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn iada36ea425845a54(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
	let mut x10 = Z2;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 48u32);
	x6 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<2> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<2> = lo(x10);
			let t18 = ge64(cat_w(t17, Z2), x3);
			let t19 = t16 & t18;
			let t20: R<2> = lo(x10);
			let t21 = lt64(cat_w(t20, Z2), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25: R<2> = lo(x10);
				let t26 = cat_w(t25, Z2) - x3;
				let t27 = ifd3d36bedc978f1c(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64(1u64);
		x8 = t30 & x5;
		t1 = t1 & live;
	}
	res
}

/// `clif_f16_side`.
pub(super) unsafe fn iadac13b4073541e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = if09668606600aa7b(l, lid0, live, t0, t10);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x11 = t11 & t12;
	let t13 = Z2;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z2;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x11 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23 = if09668606600aa7b(l, lid0, t17, t22, x8);
		let t24 = ic65a01c882b55ec6(l, lid0, t17, x0, x1, x4, t23, 2u32);
		let t25: R<2> = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = t26 * x11;
	let t28 = x7 + t27;
	let t29 = if09668606600aa7b(l, lid0, live, t28, x8);
	let t30 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = t26 * x10;
	x14 = x7 + t31;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t32: R<2> = lo(x15);
	x17 = cat_w(t32, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		let t34 = clt_r(x19, x13);
		t33 = t33 & t34;
		if !any(&t33) { break; }
		let t35 = x14 + x19;
		let t36 = if09668606600aa7b(l, lid0, t33, t35, x8);
		x20 = ic65a01c882b55ec6(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = x20 | splat64(x16);
		let t38 = x17 & splat64(!x16);
		x21 = t37 - t38;
		let t39: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t40 = t39 & x17;
		let t41 = x20 ^ x17;
		let t42 = !t41;
		let t43 = !x21;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x22 = splat64(x16) & t45;
		x23 = x13 - x19;
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = Z4;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = t46 * x23;
			let t52: R<2> = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = t53 - splat64(1u64);
			let t55 = x22 & t54;
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = i4b09f1674e15d1ae(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t60: R<2> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t61 = splat(15u32);
	x24 = t60 & t61;
	let t62 = splat(1u32);
	let t63 = x10 - t62;
	let t64 = t26 * t63;
	let t65 = x7 + t64;
	let t66 = if09668606600aa7b(l, lid0, live, t65, x8);
	let t67 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = x14 + x25;
	let t69 = x12 * x24;
	let t70 = t68 + t69;
	x26 = if09668606600aa7b(l, lid0, live, t70, x8);
	let t71 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t72 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t71 & t72;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn iadbdb9a870973c9f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = t42 & t49;
		{
			res = bsl_r(t50, t48, res);
			live = live & !t50;
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 56);
		x6 = i3e28a35b8784092f(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 56);
			let t65 = clt_r(t62, t64);
			let t66 = t60 & t65;
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 56);
			let t69: R<2> = lo(x5);
			let t70 = t68 + cat_w(t69, Z2);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t66 & t73;
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 56);
			let t77 = x5 + t61;
			let t78: R<2> = lo(t77);
			let t79 = t76 + cat_w(t78, Z2);
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = t74 & t82;
			let t84 = live & t83;
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 56);
				let t87 = splat(2u32);
				let t88 = x5 + t87;
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 56);
				x7 = ia06205cb649db67e(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = Z2;
				let t93 = t84 & t91;
				let t94 = t84 & !t91;
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 56);
					let t97 = x5 + t87;
					let t98: R<2>;
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words4(t96);
						let t101 = words2(t97);
						let t102 = words2(x7);
						let mut t103 = [0u32; 8];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs2(t103);
					} else {
						t98 = i3e28a35b8784092f(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = t109 & t111;
				let t113 = t84 & t112;
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t114 = x6 - t56;
					let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t116 = splat(65536u32);
					let t117 = t116 + t115;
					let t118 = x8 - t58;
					let t119 = t117 + t118;
					res = bsl_r(t113, t119, res);
					live = live & !t113;
				}
			}
			if any(&live) {
				let t120 = i39de85c81bc55f60(l, lid0, live, x6);
				let mut t121 = Z2;
				let t122 = live & t120;
				let t123 = live & !t120;
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `delta_sort_start`.
pub(super) unsafe fn iaf4556555507fd86(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	let t7 = Z2;
	sta_u32(t6, live, t7);
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn iaf4f384d9e8f5e36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = i2520c6723b5c2b72(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn ib02b39ae344eb726(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		sta_u32(x1, t2, x0);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			sta_u32(x1, t6, t14);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ib0540f915d7f7f09(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat64((((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat(t13[j]);
				let t19 = iadac13b4073541e1(l, lid0, splat(u32::MAX), t16, t17, x2.wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t9 = regs4(t14);
		} else {
			t9 = iadac13b4073541e1(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn ib0678de897f35600(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i66749d42ed598dfb(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i5e81ecd502428075(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `merge_ranges_inner`.
pub(super) unsafe fn ib0a333f284e97949(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = i44320737b8ba6a8a(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = t32 + t1;
		let t34 = clt_r(x9, t33);
		let t35 = live & t34;
		if any(&t35) {
			let t36 = i44320737b8ba6a8a(l, lid0, t35, t10.as_ptr() as *const u8, 0u32);
			let t37 = ic98630a5463dc2aa(l, lid0, t35, x12, t36);
			i25d0fbc36e59ad03(l, lid0, t35, x12, t31.as_ptr() as *const u8, 0u32, t37.as_ptr() as *const u8, 0u32, x9);
		}
		let t38 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 184);
		let t41 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t42 = t40 * t41;
		let t43 = clt_r(x9, t42);
		let t44 = live & t43;
		if any(&t44) {
			let t45 = if095d4b4a46fb21a(l, lid0, t44, t10.as_ptr() as *const u8, 0u32, x12);
			let t46 = ix_on(t44, t14);
			let t47 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t46, 64);
			let t48 = ix_on(t44, t14);
			let t49 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t48, 40);
			let t50 = ix_on(t44, t14);
			let t51 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t50, 40);
			let t52 = splat(32u32);
			let t53 = i7b686d80dd133358(l, lid0, t44, t47, t52, t49, t51);
			i4f0a289306c4fa31(l, lid0, t44, x12, t31.as_ptr() as *const u8, 0u32, t45.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `phase_ixoffs`.
pub(super) unsafe fn ib14df1659986a7f1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let mut t5x = [0u32; 8];
	let mut t5y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4))]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = t7 + t3;
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	x7 = i6055575a4875edd9(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x8 = Z2;
		let t12 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words2(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words2(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words2(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words2(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words2(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words2(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words2(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words2(x8);
					t23[j] = x8_j as u32;
					x8 = regs2(t23);
					let mut t24 = words2(x9);
					t24[j] = x9_j as u32;
					x9 = regs2(t24);
					let mut t25 = words2(x10);
					t25[j] = x10_j as u32;
					x10 = regs2(t25);
					let mut t26 = words2(x11);
					t26[j] = x11_j as u32;
					x11 = regs2(t26);
				}
				break;
			}
			let t27 = clt_r(x8, x9);
			t13 = t13 & t27;
			if !any(&t13) { break; }
			let t28 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1))));
			let t29 = iota(x1i);
			let t30 = ix_on(t13, t29);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ix_on(t13, t0);
			let t33 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t32, 200);
			let t34 = x5 * t33;
			let t35 = t34 + x10;
			let t36 = splat(4u32);
			let t37 = t36 * t35;
			let t38 = x3 + t37;
			let t39: R<2> = lo(t38);
			let t40 = t31 + cat_w(t39, Z2);
			x11 = lda_u32(t40, t13);
			let t41 = ix_on(t13, t29);
			let t42 = ld_u64(x1b as *const u8, t41, 40);
			let t43 = ix_on(t13, t29);
			let t44 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t43, 40);
			let t45 = splat(8u32);
			let t46 = t45 * x11;
			let t47 = t44 + t46;
			let t48: R<2> = lo(t47);
			let t49 = t42 + cat_w(t48, Z2);
			let t50 = lda_u64(t49, t13);
			let t51: R<2> = lo(t50);
			let t52 = ix_on(t13, t0);
			let t53 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t52, 200);
			let t54 = t53 - t3;
			let t55 = t51 & t54;
			let t56 = clt_r(t55, x6);
			let t57 = t13 & t56;
			{
				let t58 = x10 + t3;
				x8 = bsl_r(t57, t58, x8);
			}
			let t59 = t13 & !t56;
			{
				x9 = bsl_r(t59, x10, x9);
			}
		}
		let t60 = splat(32u32);
		let t61 = x7 + t60;
		let t62 = i1c43e472eaa43ec5(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = t63 * x6;
		let t65 = t62 + t64;
		let t66: R<2> = lo(t65);
		let t67 = x0 + cat_w(t66, Z2);
		sta_u32(t67, live, x8);
	}
}

/// `probe_next`.
pub(super) unsafe fn ib1fcabc27747fb5f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64(104u64);
			let t5 = lda_u32(t4, t3);
			let t6 = x0 + splat64(108u64);
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = x0 + splat64(96u64);
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = Z2;
			let t15 = t3 & t13;
			let t16 = t3 & !t13;
			if any(&t15) {
				let t17 = x0 + splat64(8u64);
				let t18 = lda_u64(t17, t15);
				let t19 = x0 + splat64(100u64);
				let t20 = lda_u32(t19, t15);
				let t21 = x0 + splat64(104u64);
				let t22 = lda_u32(t21, t15);
				let t23: R<2>;
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words4(t18);
					let t26 = words2(t20);
					let t27 = words2(t22);
					let mut t28 = [0u32; 8];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i404005bbc0bf0ff4(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs2(t28);
				} else {
					t23 = i404005bbc0bf0ff4(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = x0 + splat64(104u64);
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = x0 + splat64(104u64);
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = t37 + t12;
			sta_u32(t36, t3, t39);
			let t40 = x0 + splat64(8u64);
			let t41 = t40 + splat64(32u64);
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = x0 + splat64(8u64);
			let t45 = t44 + splat64(36u64);
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = t43 | t47;
			let t49 = t3 & t48;
			if any(&t49) {
				t9 = t9 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t50) {
				let t51 = x0 + splat64(8u64);
				let t52 = x0 + splat64(92u64);
				let t53 = lda_u32(t52, t50);
				let t54 = ifc2a40900fa1a2f6(l, lid0, t50, t51, x1, t53);
				let t55 = x0 + splat64(72u64);
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = x0 + splat64(96u64);
					let t60 = lda_u32(t59, t58);
					let t61 = Z2;
					let t62 = ceq_r(t60, t61);
					let t63 = t58 & t62;
					{
						let t64 = x0 + splat64(108u64);
						let t65 = lda_u32(t64, t63);
						let t66 = x0 + splat64(104u64);
						sta_u32(t66, t63, t65);
					}
					t9 = t9 | t58;
				}
				let t67: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r])));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = x0 + splat64(80u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = x0 + splat64(84u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = x0 + splat64(8u64);
					let t77: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = ie739b13277d0e272(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = t67 & t78;
					{
						res = bsl_r(t79, x1, res);
						live = live & !t79;
					}
				}
			}
			t3 = t3 & live;
		}
		let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t80) {
			let t81 = x0 + splat64(88u64);
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = t80 & t84;
			{
				res = bsl_r(t85, t83, res);
				live = live & !t85;
			}
			let t86: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r])));
			if any(&t86) {
				let t87 = x0 + splat64(88u64);
				let t88 = lda_u32(t87, t86);
				i1eaf96ad10a2aa68(l, lid0, t86, x0, t88);
			}
		}
		let t89 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `phase_parts`.
pub(super) unsafe fn ib3e1622282fc8001(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<4>, x4: R<2>) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, x4);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x5_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on(live, t1);
	x5_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on(live, t1);
	x5_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x5_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on(live, t1);
	x5_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on(live, t1);
	x5_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words2(live);
	for j in 0..8 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = i218c989061feeee2(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words2(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = ic282875e4227366c(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = ic282875e4227366c(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = t11 - t12;
	let t14 = words2(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), Z2);
	let t16 = words2(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), Z2);
	let t18 = words2(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), Z2);
	let t20 = words2(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), Z2);
	let t22 = words2(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t23 = ib5943c7806a6750c(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		i5367c6b9f8ed34ff(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `syms_n`.
#[inline]
pub(super) unsafe fn ib4d4ea5f521330a7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn ib5943c7806a6750c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ib6b8fd2be85f6190(l: &Launch, lid0: u32, x0: R<4>, x1: R<2>, x2: R<4>, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !any(&t2) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = Z2;
		let t6 = !t4;
		{
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
			let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
			let t9 = cat_w(t7, t8);
			let t10 = x0 + t9;
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t3 - x13;
			let t27 = cat_w(lo(t26), Z2);
			let t28 = iccde66a80b979156(l, lid0, t23, t27);
			let t29 = cat_w(lo(x11), Z2);
			let t30 = iccde66a80b979156(l, lid0, t23, t29);
			let t31 = t28 + t30;
			t24 = bsl_r(t23, t31, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t32 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t33 = ne64(x2, splat64(0u64));
		let t34 = cne_r(x11, t0);
		let t35 = t33 & t34;
		{
			let t36 = splat(x3);
			let t37 = t36 + x4;
			let t38 = t37 + x14_0;
			let t39 = t3 - x13;
			let t40 = cat_w(lo(t39), Z2);
			let t41 = icfbf8716a3017b01(l, lid0, t35, x2, t38, t40);
			let t42 = cat_w(lo(x11), Z2);
			let t43 = icfbf8716a3017b01(l, lid0, t35, x2, t41, t42);
		}
		x4 = x4 + x14_4;
		let t44 = cne_r(x12_4, t0);
		if any(&t44) {
			let t45 = splat(1u32);
			x8 = x12_4 - t45;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `rr_first`.
pub(super) unsafe fn ib6c491e611a23868(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = i4f27b34ba10b95d3(l, lid0, live, t1, t2, x1);
	return res;
}

