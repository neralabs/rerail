//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_walk`.
pub(super) unsafe fn i281e5972e2264b4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x8, mut x14] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i68e6939da381c09b(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
			t4 = and_r(t4, live);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = and_r(t4, t6);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = [Z; 8];
		x6 = t8;
		x7 = i9a00992fc07bdd57(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = and_r(t9, t10);
			if !any(&t9) { break; }
			let t11 = ia57d28089ec3f1a9(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = and_r(t9, t13);
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = [Z; 8];
				let t17 = and_r(t14, t15);
				let t18 = bic_r(t14, t15);
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = sub_r(x6, t14);
			}
			let t20 = and_r(t9, live);
			x7 = i90b4a5babc74de4c(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = bic_r(live, t24);
				t24 = and_r(t24, live);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = and_r(t24, t26);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = and_r(live, t28);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = bic_r(live, t30);
					t30 = and_r(t30, live);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = and_r(t30, t32);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = and_r(live, t34);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = bic_r(live, t36);
						t36 = and_r(t36, live);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = and_r(t36, t38);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i6d3c206988d70abb(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = and_r(t39, t40);
						{
							res = bsl_r(t41, x9, res);
							live = bic_r(live, t41);
						}
						t39 = and_r(t39, live);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = and_r(t39, t42);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words8(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), [Z; 8]);
							let t47 = words8(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words8(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24)));
							let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24)));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = add64(splat64((x10.as_mut_ptr() as *const u8) as usize as u64), t51);
							let t53 = cat_w(lo(t52), hi(t52));
							i240b7065c10228f7(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(0i32 != 0) { break; }
						}
						x11 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = and_r(live, t54);
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((-1i32) as i64) as u64);
								x12 = ifaca1346c52a5be0(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = and_r(t56, t58);
								{
									res = bsl_r(t59, x12, res);
									live = bic_r(live, t59);
								}
								t56 = and_r(t56, live);
								if any(&t56) {
									let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t56 = and_r(t56, t60);
								}
								if !any(&t56) { break; }
							}
						}
						if any(&live) {
							x13 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = and_r(live, t61);
							{
								res = bsl_r(t62, t7, res);
								live = bic_r(live, t62);
							}
							if any(&live) {
								let t63 = i68e6939da381c09b(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = and_r(live, t65);
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = bic_r(live, t67);
										t67 = and_r(t67, live);
										if any(&t67) {
											let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t67 = and_r(t67, t69);
										}
										if !any(&t67) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i9a00992fc07bdd57(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										let t71 = cne_r(x15, t7);
										t70 = and_r(t70, t71);
										if !any(&t70) { break; }
										let mut t72 = [Z; 8];
										let t73 = id2ba2a872d71a4dc(l, lid0, t70, &mut (*x0), x15);
										let t74 = mvn_r(t73);
										let t75 = and_r(t70, t74);
										if any(&t75) {
											t72 = orr_r(t72, t75);
										}
										let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r]));
										if any(&t76) {
											x16 = i68e6939da381c09b(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = and_r(t76, t78);
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = ia8f3011f2b7d1ebc(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = and_r(t80, t82);
													{
														res = bsl_r(t83, x17, res);
														live = bic_r(live, t83);
													}
													t80 = and_r(t80, live);
													if any(&t80) {
														let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t80 = and_r(t80, t84);
													}
													if !any(&t80) { break; }
												}
											}
											let t85 = bic_r(t76, t78);
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = and_r(t85, t87);
												if any(&t88) {
													x18 = i0c4f6cf5bafe883b(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = and_r(t88, t89);
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = bic_r(live, t91);
															t91 = and_r(t91, live);
															if any(&t91) {
																let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t91 = and_r(t91, t93);
															}
															if !any(&t91) { break; }
														}
													}
													let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r]));
													if any(&t94) {
														let t95 = i68e6939da381c09b(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = and_r(t94, t96);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = bic_r(live, t98);
																t98 = and_r(t98, live);
																if any(&t98) {
																	let t100 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = and_r(t98, t100);
																}
																if !any(&t98) { break; }
															}
														}
														let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r]));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = ia8f3011f2b7d1ebc(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = and_r(t102, t104);
																{
																	res = bsl_r(t105, x19, res);
																	live = bic_r(live, t105);
																}
																t102 = and_r(t102, live);
																if any(&t102) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t102 = and_r(t102, t106);
																}
																if !any(&t102) { break; }
															}
														}
													}
												}
												let t107 = bic_r(t85, t87);
												if any(&t107) {
													let t108 = splat(27u32);
													let t109 = ceq_r(x16, t108);
													let t110 = and_r(t107, t109);
													if any(&t110) {
														x20 = i0c4f6cf5bafe883b(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = and_r(t110, t111);
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = bic_r(live, t113);
																t113 = and_r(t113, live);
																if any(&t113) {
																	let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t113 = and_r(t113, t115);
																}
																if !any(&t113) { break; }
															}
														}
														let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r]));
														if any(&t116) {
															loop {
																let t117 = words8(t116);
																for j in 0..32 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words8(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), [Z; 8]);
																let t121 = words8(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words8(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((-1i32) as i64) as u64);
																let t124 = words8(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words8(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = ic0967718bb04cf66(l, lid0, t116, &mut (*x0), x20);
																let t127 = words8(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48)));
																let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48)));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = add64(splat64((x21.as_mut_ptr() as *const u8) as usize as u64), t130);
																let t132 = cat_w(lo(t131), hi(t131));
																i240b7065c10228f7(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																let t134 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t133 = and_r(t133, t134);
																if !any(&t133) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i0c4f6cf5bafe883b(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = and_r(t133, t136);
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = bic_r(live, t138);
																		t138 = and_r(t138, live);
																		if any(&t138) {
																			let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t138 = and_r(t138, t140);
																		}
																		if !any(&t138) { break; }
																	}
																}
																let t141 = and_r(t133, live);
																if any(&t141) {
																	loop {
																		let t142 = words8(t141);
																		for j in 0..32 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words8(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), [Z; 8]);
																		let t146 = words8(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words8(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((-1i32) as i64) as u64);
																		let t149 = words8(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64((x22 as i64) as u64);
																		let t151 = words8(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), [Z; 8]);
																		let t153 = words8(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48)));
																		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48)));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = add64(splat64((x24.as_mut_ptr() as *const u8) as usize as u64), t156);
																		let t158 = cat_w(lo(t157), hi(t157));
																		i240b7065c10228f7(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = i24b1100de01962dd(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = and_r(t159, t160);
																		{
																			res = bsl_r(t161, x25, res);
																			live = bic_r(live, t161);
																		}
																		t159 = and_r(t159, live);
																		if any(&t159) {
																			let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t159 = and_r(t159, t162);
																		}
																		if !any(&t159) { break; }
																	}
																}
																let t163 = and_r(t133, live);
																let t164 = x22;
																x22 = x22.wrapping_add(1u32);
																t133 = and_r(t133, live);
															}
														}
													}
													let t165 = bic_r(t107, t109);
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = bic_r(live, t166);
															t166 = and_r(t166, live);
															if any(&t166) {
																let t168 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t166 = and_r(t166, t168);
															}
															if !any(&t166) { break; }
														}
													}
												}
											}
											let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r]));
											if any(&t169) {
												let t170 = add64(x14, splat64(1i64 as u64));
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = and_r(t70, live);
										let t173 = i90b4a5babc74de4c(l, lid0, t172, &mut (*x0), x13, x15);
										x15 = bsl_r(t172, t173, x15);
										t70 = and_r(t70, live);
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = bic_r(live, live);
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

/// `docs_seal`.
pub(super) unsafe fn i28a2ce65e3a05fca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(32u32);
	let t3 = add_r(t2, t1);
	let t4 = add64(x0, splat64(320u64));
	let t5 = cat_w(lo(t3), [Z; 8]);
	sta_u64(t4, live, t5);
	let t6 = add64(x0, splat64(328u64));
	let t7 = cat_w(lo(x1), [Z; 8]);
	sta_u64(t6, live, t7);
}

/// `layer_part_of`.
pub(super) unsafe fn i28f50b892717c7e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = add64(x0, splat64(48u64));
		let t9 = lda_u32(t8, t6);
		let t10 = id5c57e3934a0d1aa(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i291fcd6d68aff8a7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i29ccffc0360ec9ae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32))));
	x4 = if8d0af82f9993190(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = ic1336bbd8cb2d6f4(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
			let t10 = i0df7a8b996293ad9(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = if3baf779d656b2d7(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = and_r(t17, splat64(!255u64));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41 = ia1f79452d99a94fd(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `layer_kills`.
pub(super) unsafe fn i29e7d52b0c9a98f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = if40f2a8125b1217b(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7 = i1078e0cef239de12(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i24ece5afc9166e0f(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i24ece5afc9166e0f(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 4160);
			ib92b121bf453a12e(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i24ece5afc9166e0f(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i24ece5afc9166e0f(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn i29e9ad4ba9496e46(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = icd75450f188c3c91(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `probe_of`.
pub(super) unsafe fn i2aa68c041d34e609(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [[u8; 112]; 32] {
	let mut x4 = [[0u8; 112]; 32];
	let mut live = k;
	let mut res: [[u8; 112]; 32] = [[0u8; 112]; 32];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 112));
	let t3 = splat(x1);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat(4294967295u32);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = splat(x1);
	let t8 = words8(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = splat(x2);
	let t10 = words8(t1);
	stj_u32(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words8(t1);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = splat(2u32);
	let t13 = words8(t1);
	stj_u32(live, t12, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = words8(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = [Z; 8];
	let t16 = words8(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t16[j] as usize * 112));
	let t17 = words8(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	for j in 0..32 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i2ab20df25aa63d94(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = ie69b0dc669609778(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = iabc9d291156ba946(l, lid0, live, x0);
		let t4 = i3d43abe672737eb5(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !any(&t7) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = i43abcec848c30cd3(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn i2b30bb6bb5f1f5fe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i3aa3db96d2048988(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = i3aa3db96d2048988(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = i3aa3db96d2048988(l, lid0, live, t49, t48);
	let t51 = id9fd9d4294b96504(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `sk_count`.
pub(super) unsafe fn i2ba92bb23cdfd441(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i3cee533107216544(l, lid0, live, x1);
	let t0 = add64(x0, splat64(336u64));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t3 = cat_w(t1, t2);
	let t4 = add64(t0, t3);
	let t5 = lda_u32(t4, live);
	let t6 = i9092aa9702d85240(l, lid0, live, x1);
	let t7: [uint32x4_t; 8] = lo(x2);
	let t8 = mul_r(t6, t7);
	let t9 = add_r(t5, t8);
	let t10 = add64(x0, splat64(336u64));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t13 = cat_w(t11, t12);
	let t14 = add64(t10, t13);
	sta_u32(t14, live, t9);
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i2bcda319c072be30(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = i560f8a67448c17b2(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i3eeef60a770352be(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64(arg0 as usize as u64);
		let t25 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = i3aa3db96d2048988(l, lid0, live, t24, t25);
		i3f48eb70e346f208(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t26);
	}
}

/// `runs_claim`.
pub(super) unsafe fn i2c1f611ad0d30e82(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i4d5a6c6a683752ed(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i4d5a6c6a683752ed(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn i2e35021f32fc43f1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id3009ad437822de7(l, lid0, splat(u32::MAX), t26, t27);
	i52ed5215ad5b21a4(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i2e3aab8968491d91(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = ieff43c33fdf05b36(l, lid0, live, x0, x1, x2);
	let t1 = if51009644a07d42b(l, lid0, live, x0, t0);
	res = i0d8f27951cfc1642(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i2ec1f4d2e0dc22da(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i00149b313a90e6ca(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn i2f387fa71d331e76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i7bdfe0ba808e2787(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t5);
		let t7 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i52afc8b60d8b61cd(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !any(&t15) { break; }
			let t18 = ie5daeb82474b3ea7(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i52afc8b60d8b61cd(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t5);
				let t27 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i52afc8b60d8b61cd(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !any(&t34) { break; }
					let t37 = ie5daeb82474b3ea7(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t38, t39);
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i8dedf607697855fa(l, lid0, t40, t42, t43, x11, t44);
								i9e124a2980d8d3e6(l, lid0, t40, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat((-1i32) as u32);
							i9cf9a95a46b6e22b(l, lid0, t40, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i52afc8b60d8b61cd(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i5e026348d6f7ab1b(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = id6b20a3ee2236617(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t60, t61);
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i8dedf607697855fa(l, lid0, t62, t64, t65, t66, t67);
								i9e124a2980d8d3e6(l, lid0, t62, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat((-1i32) as u32);
							i9cf9a95a46b6e22b(l, lid0, t62, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(live, t74);
			{
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i6f2b3e0d80838e58(l, lid0, t75, x2, x3, t77);
					i9e124a2980d8d3e6(l, lid0, t75, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(1i32 as u32);
				i9cf9a95a46b6e22b(l, lid0, t75, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_col_at`.
pub(super) unsafe fn i2ff0ce83733b14a3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [[Z; 16]; 26];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, x4);
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), [Z; 8]);
	x9 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x8);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = add64(x10, splat64(1u64));
	let t6 = ia14ed68f876b6214(l, lid0, live, x11);
	x12 = cat_w(lo(t6), [Z; 8]);
	x13 = sub64(splat64(63u64), x12);
	x14 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x13);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = add64(x15, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x8);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = sub64(x9, x17);
	x19 = add64(x8, x13);
	x20 = add64(x19, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x20);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = add64(x22, x21);
	let t16: [uint32x4_t; 8] = lo(x20);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = add64(x24, splat64(18446744073709551615u64));
	x26 = and_r(x18, x25);
	x27 = shl64(x23, 3u64 as u32);
	x28 = add64(x4, x27);
	let t19 = add64(x28, splat64(8u64));
	let t20 = add64(x0, t19);
	x29 = lda_u64(t20, live);
	x30 = add64(x4, x29);
	x31 = cat_w(lo(x7), [Z; 8]);
	x32 = mul64(x26, x31);
	x33 = add64(x30, x32);
	res = x33;
	return res;
}

/// `cache_order`.
pub(super) unsafe fn i3002c0f474a1d46f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64(x2b.wrapping_add(64u64 as usize) as usize as u64), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i8c9ea2d01bbb3867(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `state_end`.
pub(super) unsafe fn i32d684024ba1f211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = i0b071a6115a4409a(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `merge_ranges_inner`.
pub(super) unsafe fn i33204c60c05c59d3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = if446697f461d4b94(l, lid0, live, t23, t25, t30);
		let t32 = i37147ea1b8c0618a(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i37147ea1b8c0618a(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i76642e1212a216b0(l, lid0, t36, x12, t37);
			i1e7806a7109bae46(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i6ddc94641ac60ef4(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i6a38ceace40a3b1f(l, lid0, t45, t48, t1, t50, t52);
			i61a4ab9dbc0417b7(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `rr_entry`.
pub(super) unsafe fn i333ba78f21395e1e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(8u64));
	let t3 = lda_u64(t2, live);
	let t4 = add64(x0, splat64(32u64));
	let t5 = i91c8488295204861(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = mul_r(t6, t5);
	let t8 = splat(336u32);
	let t9 = add_r(t8, t7);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(t1, cat_w(t10, [Z; 8]));
	res = lda_u32(t11, live);
	return res;
}

/// `clif_rows_len`.
pub(super) unsafe fn i33671ffa77abe8e5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = add64(x0, splat64(x2));
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `cache_index_room`.
pub(super) unsafe fn i339371d898309409(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie69b0dc669609778(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = mul_r(t1, t0);
	let t2 = idf8dd012b0d6444e(l, lid0, live, x0);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t8);
		let t13 = splat(32u32);
		let t14 = add_r(t13, t12);
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = [Z; 8];
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn i352c8798ba7c159f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(31u32);
	let t1 = and_r(x1, t0);
	let t2 = bits(&live);
	let t3 = words8(x0);
	let t4 = words8(t1);
	let mut t5 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t4[j] as usize & 31) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs8(t5);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn i35734a1bfff3cade(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i3599c82b9108d51c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = add64(x0, splat64(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64));
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i59c243a4c5a3bb09(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = mul_r(t7, x3);
		let t9 = splat(x4);
		let t10 = add_r(t8, t9);
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t10);
		let t13 = add_r(t6, t12);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i359d6cccd20672f8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ic47ea85c887326d9(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i7e7903407f1c4641(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib85fb53811211d6f(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib85fb53811211d6f(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = ie32bc0c1b30dd40b(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn i360dd953f9b48d5e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ic1bcbe92aa148037(l, lid0, live, x9);
					}
					if t6 {
						i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = ifaafd287af2154ab(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i703d19320c35c758(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i703d19320c35c758(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_arity`.
pub(super) unsafe fn i37147ea1b8c0618a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(0u64));
	res = lda_u32(t3, live);
	return res;
}

/// `cache_reindex`.
pub(super) unsafe fn i37f5b44da77308bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = idf8dd012b0d6444e(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = ie69b0dc669609778(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = mul_r(t4, t3);
		let t5 = add64(x0, splat64(352u64));
		let t6 = lda_u64(t5, live);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = splat(384u32);
		x2 = add_r(t8, t7);
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: [uint32x4_t; 8] = lo(x2);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = [Z; 8];
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = add_r(x2, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			if !(x3 < 4u32) { break; }
			let t22: [uint32x4_t; 8] = lo(x2);
			let t23 = add64(x0, cat_w(t22, [Z; 8]));
			let t24 = add64(t23, splat64(8u64));
			let t25 = add64(t24, splat64(2u32.wrapping_mul(x3) as u64));
			let t26 = splat(0u16 as u32);
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = add_r(x2, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = add_r(x2, t32);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = and_r(t36, t38);
			if !any(&t36) { break; }
			let t39 = splat(32u32);
			let t40 = add_r(x2, t39);
			let t41 = splat(4u32.wrapping_mul(x4));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x0, cat_w(t43, [Z; 8]));
			sta_u32(t44, t36, t16);
			let t45 = and_r(t36, live);
			let t46 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = add_r(x2, t47);
		let t49 = mul_r(t17, x1);
		let t50 = add_r(t48, t49);
		let t51 = sub_r(t50, t8);
		let t52 = add64(x0, splat64(352u64));
		let t53 = cat_w(lo(t51), [Z; 8]);
		sta_u64(t52, live, t53);
		let t54 = add64(x0, splat64(360u64));
		let t55 = cat_w(lo(x2), [Z; 8]);
		sta_u64(t54, live, t55);
		let t56 = add64(x0, splat64(368u64));
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			let t59 = clt_r(x5, x2);
			t58 = and_r(t58, t59);
			if !any(&t58) { break; }
			let t60 = add_r(x5, t17);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: [uint32x4_t; 8] = lo(x5);
			let t66 = add64(x0, cat_w(t65, [Z; 8]));
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = and_r(t64, t69);
			let t71 = and_r(t58, t70);
			{
				i8e42206bed4a0f81(l, lid0, t71, x0, x5);
			}
			let t72 = and_r(t58, live);
			x5 = i21023db6043adcdf(l, lid0, t72, x0, x5);
		}
	}
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn i39211362f589586c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64));
	res = lda_u32(t0, live);
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn i3960550fa548549b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i866f42f5c3e17c3c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `cand_id`.
pub(super) unsafe fn i39621884ef14baf5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(a2);
		let t4 = add_r(t3, x2);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = sub_r(x2, t5);
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = and_r(t8, t10);
			t6 = and_r(t6, t11);
			if !any(&t6) { break; }
			let t12 = splat64(arg0 as usize as u64);
			let t13 = i0b071a6115a4409a(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = i1078e0cef239de12(l, lid0, t6, x4_16);
			let t18 = ic2b077ecb1c51c85(l, lid0, t6, x4_16);
			x6 = sub_r(t18, x5);
			let t19 = clt_r(x2, x6);
			let t20 = and_r(t6, t19);
			if any(&t20) {
				let t21 = add_r(x5, x2);
				let t22 = splat(1u32);
				let t23 = i24ece5afc9166e0f(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = [Z; 8];
				let t27 = and_r(t20, t25);
				let t28 = bic_r(t20, t25);
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = bic_r(live, t20);
			}
			let t29 = and_r(t6, live);
			if any(&t29) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t30 = and_r(t6, live);
			t6 = and_r(t6, live);
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i3a121612f3c32461(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = if446697f461d4b94(l, lid0, live, t23, t25, t30);
		let t32 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i4b7b483fb4257258(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			ib6914b1a71457aa2(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i6ddc94641ac60ef4(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			iaaf77e490668ede2(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn i3aa3db96d2048988(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i5407cb1b4c56695a(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i3be7c90ae2edef57(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = iba54db7570ccd00e(l, lid0, x7, x8);
		if ((x4) as u64 + 31) < ((x8) as u64) {
		} else if (((x4) as u64 + 31) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = add64(x7, x9);
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = and_r(live, t2);
			{
				let t4 = add64(x7, x9);
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(31u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		{
			let t9: [uint32x4_t; 8] = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	let t16 = add64(splat64(x10), x7);
	x14_0 = sub64(t16, x0);
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 32];
	let t18 = words16(x14_0);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[32 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i3bf09c95d49d8a04(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i89e99d3cea14ab12(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u64, x0);
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i3cac1e26ebfc222e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = if4df3b10355e4e81(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !any(&t10) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = i7e6161964ad8fb6b(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = i7e6161964ad8fb6b(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i7e6161964ad8fb6b(l, lid0, live, x1, t35);
	return res;
}

/// `delta_wide_grid`.
pub(super) unsafe fn i3cc9a4d321dcce46(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i92de7959789bac49(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn i3cee533107216544(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = and_r(lo(t0), t1);
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn i3d3a903536bf0e29(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [[Z; 8]; 8];
	let [mut x16, mut x17] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = id3009ad437822de7(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x19 = ic9f514fdb97b9ae0(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8, 0u32);
	x20 = ifbc0c8b0d6778c3e(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t22 = live;
	loop {
		let t23 = iota(x22);
		let t24 = clt_r(t23, x20);
		t22 = and_r(t22, t24);
		if !any(&t22) { break; }
		let t25 = ic47fc76738f77e93(l, lid0, t22, x16, t23);
		let t26 = splat64(0u64);
		let t27 = i787c9753e7e460c3(l, lid0, t22, x18.as_mut_ptr() as *const u8, 0u32, x19, t25, t26, t0, 0i32);
		let t28 = add_r(x21, t27);
		x21 = bsl_r(t22, t28, x21);
		let t29 = and_r(t22, live);
		x22 = x22.wrapping_add(x10);
	}
	let t30 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t30);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t31 = iota(x9);
		let t32 = ceq_r(t31, t0);
		let t33 = and_r(live, t32);
		{
			let t34 = i2c1f611ad0d30e82(l, lid0, t33, x17, x21);
			let t35 = bits(&t33);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t34)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		let t36 = splat(x25);
		let t37 = clt_r(t36, x20);
		if !any(&t37) { break; }
		x26 = x9.wrapping_add(x25);
		let t38 = iota(x26);
		let t39 = clt_r(t38, x20);
		let mut t40 = [Z; 8];
		let t41 = mvn_r(t39);
		if any(&t39) {
			let t42 = ic47fc76738f77e93(l, lid0, t39, x16, t38);
			let t43 = splat64(0u64);
			let t44 = i787c9753e7e460c3(l, lid0, t39, x18.as_mut_ptr() as *const u8, 0u32, x19, t42, t43, t0, 0i32);
			t40 = bsl_r(t39, t44, t40);
		}
		{
			t40 = bsl_r(t41, t0, t40);
		}
		x27 = t40;
		let t45 = if3c3d359972b271b(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t46 = iota(0u32);
		x28_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 8);
		x28_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t46, 8);
		let t47 = cne_r(x27, t0);
		if any(&t47) {
			let t48 = ic47fc76738f77e93(l, lid0, t47, x16, t38);
			let t49 = splat(x23);
			let t50 = add_r(t49, x24);
			let t51 = add_r(t50, x28_0);
			let t52 = i787c9753e7e460c3(l, lid0, t47, x18.as_mut_ptr() as *const u8, 0u32, x19, t48, x17, t51, x15_8 as i32);
		}
		x24 = add_r(x24, x28_4);
		x25 = x25.wrapping_add(x10);
	}
}

/// `cache_hash`.
pub(super) unsafe fn i3d43abe672737eb5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = add64(x2, splat64((x4 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = orr_r(x3, t6);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t8: [uint32x4_t; 8] = lo(x1);
	let t9 = shl64(cat_w(t8, [Z; 8]), 40u64 as u32);
	let t10: [uint32x4_t; 8] = lo(x0);
	let t11 = eor_r(cat_w(t10, [Z; 8]), t9);
	x5 = mul64(t11, splat64(11400714819323198485u64));
	let t12 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t12);
	let t13 = shr64(x5, 29u64 as u32);
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, 32u64 as u32);
	res = lo(t14);
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i3dd8c8f617311d08(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i5553ae692de10d98(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_rows_get`.
pub(super) unsafe fn i3de61d6a9bb5afa4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = if956984fe6f766a4(l, lid0, live, x0, x4, x6);
	x9 = i56099ada0ea07ba7(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i3def9b6c775f05a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i032d5952352d95bb(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i352c8798ba7c159f(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `shape_ix_key`.
pub(super) unsafe fn i3df1647a615bb8d1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = add64(x0, splat64(x3.wrapping_add(4u32) as u64));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = and_r(t2, live);
		if !any(&t3) { break; }
		let t4 = add64(x0, splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64));
		let t5 = lda_u8(t4, live);
		let t6 = add64(x2, splat64((x5 as u64).wrapping_mul(4u64)));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `clif_t_mask`.
pub(super) unsafe fn i3e43f4f468bc5637(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = sub64(t8, splat64(1u64));
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn i3e51a6a0a6788e3a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i4d5a6c6a683752ed(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i79e7e9b4de7e095e(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_clear_form`.
pub(super) unsafe fn i3ec9f4276114812a(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	{
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = add64(x1, cat_w(t7, [Z; 8]));
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = add64(x0, splat64(2384u64));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(t16, t19);
			let t21 = [Z; 8];
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = and_r(t22, t25);
			if !any(&t22) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r]));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r]));
			let t29 = cat_w(t27, t28);
			let t30 = add64(t26, t29);
			let t31 = [Z; 8];
			sta_u32(t30, t22, t31);
			let t32 = and_r(t22, live);
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = add64(x0, splat64(51536u64));
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r]));
			let t41 = cat_w(t39, t40);
			let t42 = add64(t38, t41);
			let t43 = [Z; 8];
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = and_r(t44, t47);
			if !any(&t44) { break; }
			let t48 = add64(x0, splat64(51536u64));
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
			let t51 = cat_w(t49, t50);
			let t52 = add64(t48, t51);
			let t53 = [Z; 8];
			sta_u32(t52, t44, t53);
			let t54 = and_r(t44, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `ord_a1`.
pub(super) unsafe fn i3ed325de99a287d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i3fd62be77bda75f4(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `phase_freeze`.
pub(super) unsafe fn i3eeef60a770352be(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i4e4e6f6e3f5f1a18(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = add64(t3, splat64(48u64));
	let t5 = lda_u8(t4, live);
	let t6 = ifbe08c4a43bfefb1(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	ic018b77eaf8d8a52(l, lid0, live, x1, t0, t5, t9);
	let t10 = i73c98f8400ee4390(l, lid0, live, x1);
	let t11 = [Z; 8];
	ic018b77eaf8d8a52(l, lid0, live, x1, t10, t11, t11);
	let t12 = iaa2f8b4993a631b0(l, lid0, live, x1);
	ic018b77eaf8d8a52(l, lid0, live, x1, t12, t11, t11);
}

/// `phase_seal`.
pub(super) unsafe fn i3f48eb70e346f208(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i4e4e6f6e3f5f1a18(l, lid0, t6, x2);
		let t8 = if77a290e38ab83ec(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = iaa2f8b4993a631b0(l, lid0, t6, x2);
		let t10 = if77a290e38ab83ec(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i73c98f8400ee4390(l, lid0, t6, x2);
		let t14 = if77a290e38ab83ec(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(live, t23);
	{
		live = bic_r(live, t24);
	}
	if any(&live) {
		let t25 = add64(x3, splat64(320u64));
		let t26 = splat64(48u64);
		sta_u64(t25, live, t26);
		let t27 = add64(x3, splat64(328u64));
		let t28 = cat_w(lo(x4), [Z; 8]);
		sta_u64(t27, live, t28);
		let t29 = ie56fccb7fd9ac568(l, lid0, live, x1b, x1i);
		let t30 = add64(x3, splat64(336u64));
		let t31 = cat_w(lo(t29), [Z; 8]);
		sta_u64(t30, live, t31);
		let t32 = add64(x3, splat64(344u64));
		let t33 = cat_w(lo(x5), [Z; 8]);
		sta_u64(t32, live, t33);
		let t34 = add64(x3, splat64(352u64));
		let t35 = cat_w(lo(x6), [Z; 8]);
		sta_u64(t34, live, t35);
		let t36 = ceq_r(x4, t4);
		let mut t37 = [Z; 16];
		let t38 = and_r(live, t36);
		let t39 = bic_r(live, t36);
		if any(&t38) {
			let t40 = iota(x0i);
			let t41 = ix_on(t38, t40);
			let t42 = ld_u64(x0b as *const u8, t41, 40);
			let t43 = ix_on(t38, t40);
			let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
			let t45: [uint32x4_t; 8] = lo(x5);
			let t46: [uint32x4_t; 8] = lo(x6);
			let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
			let t48: [uint32x4_t; 16];
			let t49 = bits(&t38);
			if t49.count_ones() <= 2 {
				let t50 = words16(t42);
				let t51 = words8(t44);
				let t52 = words16(t47);
				let mut t53 = [0u32; 64];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = splat64((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t56 = splat(t51[j]);
					let t57 = splat64((t52[32 + j] as u64) << 32 | t52[j] as u64);
					let t58 = i880979151cf7c5e4(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
				}
				t48 = regs16(t53);
			} else {
				t48 = i880979151cf7c5e4(l, lid0, t38, t42, t44, t47);
			}
			t37 = bsl_w(t38, t48, t37);
		}
		{
			let t59 = splat64(0u64);
			t37 = bsl_w(t39, t59, t37);
		}
		let t60 = add64(x3, splat64(360u64));
		sta_u64(t60, live, t37);
	}
}

/// `ord_place_pass`.
pub(super) unsafe fn i3f6f26e4a6c71144(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i6a38ceace40a3b1f(l, lid0, live, x1, x2, x4, x5);
	x9 = id5fcfd5716d0cda2(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x7);
	let t2 = add_r(x8, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x3, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(x1, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = i5158928b52ebf1f3(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = mul_r(t0, t9);
	let t11 = add_r(x9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(x3, cat_w(t12, [Z; 8]));
	sta_u32(t13, live, t5);
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn i3f713d84d3f3202a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))];
	return res;
}

/// `ord_passes`.
pub(super) unsafe fn i3fd62be77bda75f4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x1 = [Z; 8];
	x2 = 64u64;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				let mut x2_j: u64 = x2;
				loop {
					if !(x2_j < (x0_j as u64)) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x2_j = x2_j.wrapping_mul(16u64);
				}
				let mut t6 = words8(x1);
				t6[j] = x1_j as u32;
				x1 = regs8(t6);
			}
			break;
		}
		let t7: [uint32x4_t; 8] = lo(x0);
		let t8 = lt64(splat64(x2), cat_w(t7, [Z; 8]));
		t0 = and_r(t0, t8);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = sub_r(x1, t0);
		let t10 = and_r(t0, live);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

