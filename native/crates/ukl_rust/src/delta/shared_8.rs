//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_label_put`.
#[inline(never)]
pub(super) unsafe fn i7eaaba2fde60dbe7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		return;
	}
	i9483e46a87f9a6ed(l, lid0, live, x0);
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t2 = add64(x0, splat64(18768u64));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(t2, t5);
	let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64(((-1i64) as u64)));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(56u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(18768u64));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t18 = cat_w(t16, t17);
	let t19 = add64(t15, t18);
	let t20 = add64(t19, splat64((0u64).wrapping_mul(8u64)));
	sta_u64(t20, live, x1);
	let t21 = add64(x0, splat64(18768u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = add64(t25, splat64((1u64).wrapping_mul(8u64)));
	sta_u64(t26, live, x2);
	let t27 = add64(x0, splat64(64u64));
	let t28 = lda_u64(t27, live);
	let t29 = mul64(x2, x2);
	let t30 = add64(t28, t29);
	sta_u64(t27, live, t30);
}

/// `ukl_stc_window`.
#[inline(never)]
pub(super) unsafe fn i7ef8f07abe801c6f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16], x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = add64(x0, x1);
	let t2 = splat(7u32);
	let t3 = and_r(lo(t1), t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	x4 = sub64(t0, cat_w(t4, [Z; 8]));
	let t5 = addrs_w(x4, live);
	let t6 = add64(x0, x1);
	let t7 = and_r(lo(t6), t2);
	let t8 = splat(8u32);
	x5 = mul_r(t7, t8);
	x6 = ia309bdc976f74080(l, lid0, live, x3);
	x2 = and_r(x2, splat64(x6));
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = mvn_r(t11);
	let t13 = and_r(t9, t12);
	let t14: [uint32x4_t; 8] = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = orr_r(t13, t15);
	sta_u64(x4, live, t16);
	let t17 = [Z; 8];
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = add_r(x5, t19);
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = and_r(t18, t22);
	let t24 = and_r(live, t23);
	{
		x7 = sub_r(t21, x5);
		let t25 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t26: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: [uint32x4_t; 8] = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = mvn_r(t29);
		let t31 = and_r(t27, t30);
		let t32: [uint32x4_t; 8] = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = orr_r(t31, t33);
		let t35 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn i7f23467379c44067(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x4, mut x8, mut x14] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i93348e91ec15e7a7(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
			t10 = and_r(t10, live);
			if any(&t10) {
				let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t10 = and_r(t10, t12);
			}
			if !(any(&t10)) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = [Z; 8];
		x6 = t14;
		x7 = i5475825ebef91c59(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = cne_r(x7, t13);
			t15 = and_r(t15, t16);
			if !(any(&t15)) { break; }
			let t17 = if965f251d04f4e67(l, lid0, t15, x4, x7);
			let t18 = splat(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = and_r(t15, t19);
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = [Z; 8];
				let t23 = and_r(t20, t21);
				let t24 = bic_r(t20, t21);
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = sub_r(x6, t20);
			}
			let t26 = and_r(t15, live);
			x7 = i3d52022d1a64dcbf(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = and_r(live, t28);
		if any(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t31 = splat(5u32);
				res = bsl_r(t30, t31, res);
				live = bic_r(live, t30);
				t30 = and_r(t30, live);
				if any(&t30) {
					let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t30 = and_r(t30, t32);
				}
				if !(any(&t30)) { break; }
			}
		}
		if any(&live) {
			let t33 = i76c547392e2e63f0(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = and_r(live, t34);
			if any(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t37 = splat(6u32);
					res = bsl_r(t36, t37, res);
					live = bic_r(live, t36);
					t36 = and_r(t36, live);
					if any(&t36) {
						let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t36 = and_r(t36, t38);
					}
					if !(any(&t36)) { break; }
				}
			}
			if any(&live) {
				let t39 = i76c547392e2e63f0(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = and_r(live, t40);
				if any(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t43 = splat(7u32);
						res = bsl_r(t42, t43, res);
						live = bic_r(live, t42);
						t42 = and_r(t42, live);
						if any(&t42) {
							let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t42 = and_r(t42, t44);
						}
						if !(any(&t42)) { break; }
					}
				}
				if any(&live) {
					let mut t45 = live;
					loop {
						x9 = i5c84745ac56dd044(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = and_r(t45, t46);
						{
							res = bsl_r(t47, x9, res);
							live = bic_r(live, t47);
						}
						t45 = and_r(t45, live);
						if any(&t45) {
							let t48 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t45 = and_r(t45, t48);
						}
						if !(any(&t45)) { break; }
					}
					if any(&live) {
						loop {
							let t49 = words8(live);
							for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on(live, t0);
							let t51 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t50, 200);
							let t52 = iota(0u32);
							let t53 = words8(t52);
							stj_u64(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w(lo(x2), [Z; 8]);
							let t55 = words8(t52);
							stj_u64(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words8(t52);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24)));
							let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24)));
							let t59 = cat_w(lo(t57), lo(t58));
							let t60 = add64(splat64((((x10.as_mut_ptr() as *const u8)) as usize as u64)), t59);
							let t61 = cat_w(lo(t60), hi(t60));
							ib4accc27c4548351(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(((0i32) != 0)) { break; }
						}
						x11 = i76c547392e2e63f0(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = and_r(live, t62);
						if any(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64(((((-1i32) as i64)) as u64));
								x12 = ia723c6160b82215d(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = and_r(t64, t66);
								{
									res = bsl_r(t67, x12, res);
									live = bic_r(live, t67);
								}
								t64 = and_r(t64, live);
								if any(&t64) {
									let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t64 = and_r(t64, t68);
								}
								if !(any(&t64)) { break; }
							}
						}
						if any(&live) {
							x13 = i76c547392e2e63f0(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = and_r(live, t69);
							{
								res = bsl_r(t70, t13, res);
								live = bic_r(live, t70);
							}
							if any(&live) {
								let t71 = i93348e91ec15e7a7(l, lid0, live, x4, x13);
								let t72 = splat(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = and_r(live, t73);
								if any(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t76 = splat(8u32);
										res = bsl_r(t75, t76, res);
										live = bic_r(live, t75);
										t75 = and_r(t75, live);
										if any(&t75) {
											let t77 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t75 = and_r(t75, t77);
										}
										if !(any(&t75)) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(((0i64) as u64));
									x15 = i5475825ebef91c59(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										// Lanes part: each its own rounds.
										let t79 = cne_r(x15, t13);
										t78 = and_r(t78, t79);
										if !(any(&t78)) { break; }
										let mut t80 = [Z; 8];
										let t81 = i49649507f09e4211(l, lid0, t78, x4, x15);
										let t82 = mvn_r(t81);
										let t83 = and_r(t78, t82);
										if any(&t83) {
											t80 = orr_r(t80, t83);
										}
										let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r]));
										if any(&t84) {
											x16 = i93348e91ec15e7a7(l, lid0, t84, x4, x15);
											let t85 = splat(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = and_r(t84, t86);
											if any(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on(t88, t0);
													let t90 = ld_u64((x0b).wrapping_add((176u64) as usize) as *const u8, t89, 200);
													x17 = iea4f9ea94bcd560a(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = and_r(t88, t91);
													{
														res = bsl_r(t92, x17, res);
														live = bic_r(live, t92);
													}
													t88 = and_r(t88, live);
													if any(&t88) {
														let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t88 = and_r(t88, t93);
													}
													if !(any(&t88)) { break; }
												}
											}
											let t94 = bic_r(t84, t86);
											if any(&t94) {
												let t95 = splat(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = and_r(t94, t96);
												if any(&t97) {
													x18 = i76c547392e2e63f0(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = and_r(t97, t98);
													if any(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t101 = splat(9u32);
															res = bsl_r(t100, t101, res);
															live = bic_r(live, t100);
															t100 = and_r(t100, live);
															if any(&t100) {
																let t102 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t100 = and_r(t100, t102);
															}
															if !(any(&t100)) { break; }
														}
													}
													let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r]));
													if any(&t103) {
														let t104 = i93348e91ec15e7a7(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = and_r(t103, t105);
														if any(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t108 = splat(10u32);
																res = bsl_r(t107, t108, res);
																live = bic_r(live, t107);
																t107 = and_r(t107, live);
																if any(&t107) {
																	let t109 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t107 = and_r(t107, t109);
																}
																if !(any(&t107)) { break; }
															}
														}
														let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r]));
														if any(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on(t111, t0);
																let t113 = ld_u64((x0b).wrapping_add((184u64) as usize) as *const u8, t112, 200);
																x19 = iea4f9ea94bcd560a(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = and_r(t111, t114);
																{
																	res = bsl_r(t115, x19, res);
																	live = bic_r(live, t115);
																}
																t111 = and_r(t111, live);
																if any(&t111) {
																	let t116 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t111 = and_r(t111, t116);
																}
																if !(any(&t111)) { break; }
															}
														}
													}
												}
												let t117 = bic_r(t94, t96);
												if any(&t117) {
													let t118 = splat(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = and_r(t117, t119);
													if any(&t120) {
														x20 = i76c547392e2e63f0(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = and_r(t120, t121);
														if any(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t124 = splat(11u32);
																res = bsl_r(t123, t124, res);
																live = bic_r(live, t123);
																t123 = and_r(t123, live);
																if any(&t123) {
																	let t125 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t123 = and_r(t123, t125);
																}
																if !(any(&t123)) { break; }
															}
														}
														let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r]));
														if any(&t126) {
															loop {
																let t127 = words8(t126);
																for j in 0..32 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on(t126, t0);
																let t129 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t128, 200);
																let t130 = iota(0u32);
																let t131 = words8(t130);
																stj_u64(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w(lo(x2), [Z; 8]);
																let t133 = words8(t130);
																stj_u64(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words8(t130);
																stj_u64(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64(((((-1i32) as i64)) as u64));
																let t136 = words8(t130);
																stj_u64(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on(t126, t0);
																let t138 = ld_u64((x0b).wrapping_add((192u64) as usize) as *const u8, t137, 200);
																let t139 = words8(t130);
																stj_u64(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = i039c6aea1a4f3fb1(l, lid0, t126, x0b, x0i, x20);
																let t141 = words8(t130);
																stj_u64(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48)));
																let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48)));
																let t144 = cat_w(lo(t142), lo(t143));
																let t145 = add64(splat64((((x21.as_mut_ptr() as *const u8)) as usize as u64)), t144);
																let t146 = cat_w(lo(t145), hi(t145));
																ib4accc27c4548351(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																// Lanes part: each its own rounds.
																let t148 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t147 = and_r(t147, t148);
																if !(any(&t147)) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = i76c547392e2e63f0(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = and_r(t147, t150);
																if any(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t153 = splat(12u32);
																		res = bsl_r(t152, t153, res);
																		live = bic_r(live, t152);
																		t152 = and_r(t152, live);
																		if any(&t152) {
																			let t154 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t152 = and_r(t152, t154);
																		}
																		if !(any(&t152)) { break; }
																	}
																}
																let t155 = and_r(t147, live);
																if any(&t155) {
																	loop {
																		let t156 = words8(t155);
																		for j in 0..32 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on(t155, t0);
																		let t158 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t157, 200);
																		let t159 = iota(0u32);
																		let t160 = words8(t159);
																		stj_u64(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w(lo(x2), [Z; 8]);
																		let t162 = words8(t159);
																		stj_u64(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words8(t159);
																		stj_u64(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64(((((-1i32) as i64)) as u64));
																		let t165 = words8(t159);
																		stj_u64(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64(((((x22) as i64)) as u64));
																		let t167 = words8(t159);
																		stj_u64(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w(lo(x23), [Z; 8]);
																		let t169 = words8(t159);
																		stj_u64(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48)));
																		let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48)));
																		let t172 = cat_w(lo(t170), lo(t171));
																		let t173 = add64(splat64((((x24.as_mut_ptr() as *const u8)) as usize as u64)), t172);
																		let t174 = cat_w(lo(t173), hi(t173));
																		ib4accc27c4548351(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = i447ca9777f6865c8(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = and_r(t175, t176);
																		{
																			res = bsl_r(t177, x25, res);
																			live = bic_r(live, t177);
																		}
																		t175 = and_r(t175, live);
																		if any(&t175) {
																			let t178 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t175 = and_r(t175, t178);
																		}
																		if !(any(&t175)) { break; }
																	}
																}
																let t179 = and_r(t147, live);
																let t180 = x22;
																x22 = (x22).wrapping_add(1u32);
																t147 = and_r(t147, live);
															}
														}
													}
													let t181 = bic_r(t117, t119);
													if any(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t183 = splat(13u32);
															res = bsl_r(t182, t183, res);
															live = bic_r(live, t182);
															t182 = and_r(t182, live);
															if any(&t182) {
																let t184 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t182 = and_r(t182, t184);
															}
															if !(any(&t182)) { break; }
														}
													}
												}
											}
											let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r]));
											if any(&t185) {
												let t186 = add64(x14, splat64(((1i64) as u64)));
												let t187 = x14;
												x14 = bsl_w(t185, t186, x14);
											}
										}
										let t188 = and_r(t78, live);
										let t189 = i3d52022d1a64dcbf(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = and_r(t78, live);
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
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

/// `cache_commit_commit_inner`.
#[inline(never)]
pub(super) unsafe fn i7f385954dd710aa8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = splat64(((arg0) as usize as u64));
		let t11 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = add64(x10, splat64(328u64));
		let t14: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((328u64) as u64 as usize));
		let t15 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t13, live, t15);
		let t16 = add64(x10, splat64(336u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((336u64) as u64 as usize));
		let t18 = splat64(0u64);
		sta_u64(t16, live, t18);
	}
}

/// `ukl_sg_sum`.
#[inline(always)]
pub(super) unsafe fn i7f3e4ad474d4cc81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifc735fa258c087d0(l, lid0, live, x0);
	return res;
}

/// `sk_labelled`.
#[inline(always)]
pub(super) unsafe fn i7f54ce1435ba8d27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ge64s(x0, splat64(((0i64) as u64)));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = and_r(t0, t1);
	return res;
}

/// `ukl_tg_sum`.
#[inline(never)]
pub(super) unsafe fn i7f7a5196cb109211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i7f3e4ad474d4cc81(l, lid0, live, x0);
		return res;
	}
	x7 = i7f3e4ad474d4cc81(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		if any(&t3) { (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words8(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = (x9).wrapping_add(j as u32);
				loop {
					if !(((x9_j) < (x6))) { break; }
					x8_j = (x8_j).wrapping_add((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = (x9_j).wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = and_r(t4, t11);
		if !(any(&t4)) { break; }
		let mut t12: [uint32x4_t; 8];
		if all(&t4) {
			let t13 = (arg8 as *const u32).add((x9) as usize);
			t12 = [vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))];
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = [Z; 8];
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = add_r(x8, t12);
		x8 = bsl_r(t4, t18, x8);
		let t19 = and_r(t4, live);
		x9 = x9.wrapping_add(32u32);
	}
	x10 = i7f3e4ad474d4cc81(l, lid0, live, x8);
	i5fd0095a33e0e8fd(l, lid0, live);
	res = x10;
	return res;
}

/// `row_blob`.
#[inline(never)]
pub(super) unsafe fn i800df17d43518ebf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5b: *const u8, x5i: u32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (4u32))) { break; }
		let t0 = splat((x4).wrapping_add(x7));
		let t1 = i660936b70cfa89db(l, lid0, live, x2, x3, t0);
		let t2 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	res = i5ec979d24812e037(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `named_blocks_named_blocks_inner`.
#[inline(never)]
pub(super) unsafe fn i80218727d1dc6ca2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [[Z; 8]; 13];
	let [mut x16, mut x17] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x18 = ((x15_0) as u32);
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = if4695f1dfdeae7e0(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (x22))) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t22 = iota(0u32);
		let t23 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 12));
		let t24 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t24[j] as usize * 12));
		let t25 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 12));
		x25 = t0;
		let t26 = iota(x23);
		let t27 = splat(x22);
		let t28 = clt_r(t26, t27);
		let mut t29: [uint32x4_t; 8] = t28;
		if any(&t28) {
			let t30 = splat64(((arg0) as usize as u64));
			let t31 = splat(x18);
			let t32 = i4171c57bf2190fec(l, lid0, t28, t30, t31, t26);
			t29 = bsl_r(t28, t32, t29);
		}
		x26 = t29;
		if any(&x26) {
			let mut t33 = [0u8; 40];
			(t33.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t33.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t33.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t33.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t33.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t33.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t33.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t33.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t33.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t34 = i802d127f4849642b(l, lid0, x26, arg0, t33.as_ptr(), t26, (x24.as_mut_ptr() as *const u8), 0u32);
			x25 = bsl_r(x26, t34, x25);
		}
		let t35 = splat(1u32);
		let t36 = and_r(x25, t35);
		let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
		let t38 = and_r(t37, t35);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
		let t41 = and_r(t40, t35);
		x27 = add_r(t39, t41);
		let t42 = splat(3u32);
		let t43 = and_r(x25, t42);
		let t44 = cne_r(t43, t42);
		x28 = and_r(x26, t44);
		let t45 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t22, 8);
		x29_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(x28);
		{
			t46 = bsl_r(x28, t35, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t48 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x30_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t22, 8);
		x30_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x31) < (3u32))) { break; }
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((x31) & 31) as i32))));
			let t50 = and_r(t49, t35);
			let t51 = cne_r(t50, t0);
			if any(&t51) {
				let t52 = add_r(x19, x29_0);
				let t53 = x32;
				x32 = sub_r(x32, t51);
				let t54 = add_r(t52, t53);
				let t55 = ix_on(t51, t22);
				let t56 = ld_u32(((x24.as_mut_ptr() as *const u8)).wrapping_add(((((x31) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t55, 12);
				let t57 = cat_w(lo(t56), [Z; 8]);
				i570362f56da570fd(l, lid0, t51, x16, t54, t57);
			}
			let t58 = x31;
			x31 = (x31).wrapping_add(1u32);
		}
		if any(&x28) {
			let t59 = add_r(x20, x30_0);
			let t60 = splat64(((arg0) as usize as u64));
			let t61 = splat(x18);
			let t62 = splat(x15_20);
			let t63 = ifdb1bc6e33d37b9e(l, lid0, x28, t60, t61, t26, t62);
			i570362f56da570fd(l, lid0, x28, x17, t59, t63);
		}
		x19 = add_r(x19, x29_4);
		x20 = add_r(x20, x30_4);
		x21 = (x21).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t64 = iota(x9);
		let t65 = cne_r(t64, t0);
		let t66 = and_r(live, t65);
		{
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = i23aa696f2bdfa23e(l, lid0, live, x16, x19);
			let t68 = i23aa696f2bdfa23e(l, lid0, live, x17, x20);
		}
	}
}

/// `ukl_atomic_add`.
#[inline(never)]
pub(super) unsafe fn i80271ceade114d9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	res = [vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))];
	return res;
}

/// `named_row`.
#[inline(never)]
pub(super) unsafe fn i802d127f4849642b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(24u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 32];
	let mut x7: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x9: [[uint32x4_t; 8]; 6] = [[Z; 8]; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words8(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = [Z; 8];
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (3u32))) { break; }
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4u32))) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32(((x4.as_mut_ptr() as *const u8)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = add_r(t9, t10);
			let t12 = splat64(((arg0) as usize as u64));
			let t13 = splat(((a3) as u32));
			let t14 = ifdb1bc6e33d37b9e(l, lid0, live, t12, t13, x2, t11);
			let t15 = ((((x8) as u64)).wrapping_mul(8u64)) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t17 = ((a4) as u32);
		let t18 = i0eedbc321921dccd(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = and_r(live, t18);
		{
			let t20 = splat((1u32).wrapping_shl((x6) as u32));
			let t21 = orr_r(x5, t20);
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words8(t22);
			stj_u32(t19, x9[0], |j| ((x3b).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `k0_pass_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i80a7bdeb733dc4c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	res = i394eac75ede6698c(l, lid0, live, x6, x9);
	return res;
}

/// `merge_digests_inner`.
#[inline(never)]
pub(super) unsafe fn i8117f4a22bad8f65(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = ia2aa659e5846d98b(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(((arg0) as usize as u64));
	let t27 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t30 = i59cad0beffe4ce0c(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t22.as_ptr() as *const u8), 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t28, t29, t33);
	i90dda0016e4c3a65(l, lid0, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, (t34.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i8135533492e8e1c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(((0i64) as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i83f23757d3a74a3f(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `cache_col`.
#[inline(never)]
pub(super) unsafe fn i8150f7a37d234bd7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = add64(t1, splat64(8u64));
	let t3 = add64(t2, splat64((((2u32).wrapping_mul(x2)) as u64)));
	res = lda_u16(t3, live);
	return res;
}

/// `sk_hash`.
#[inline(always)]
pub(super) unsafe fn i819cc91ca6ba0719(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i49512e7e16c42d4f(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u64, x0);
	return res;
}

/// `by_pos`.
#[inline(never)]
pub(super) unsafe fn i81d1a43050762a96(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t1, 128);
	let t3 = add_r(t2, x1);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t4, 128);
	let t6 = add_r(t5, x2);
	res = i9fb14788fbdc0b24(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `consolidate_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i81ed83396efefcce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `one_chunk`.
#[inline(never)]
pub(super) unsafe fn i826d5347f511e7c5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = [Z; 8];
		let t3 = and_r(live, t1);
		let t4 = bic_r(live, t1);
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat((1u32).wrapping_shl((x1) as u32));
		let t6 = clt_r(t5, t2);
		let t7 = and_r(t6, live);
		if !(any(&t7)) { break; }
		let t8 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = (x1).wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `runs_diff`.
#[inline(never)]
pub(super) unsafe fn i8354c0011105e940(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	sta_u32(t6, live, x2);
}

/// `merge_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i8357f3d967e6d81d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		i29ad02feeea48eaa(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
	}
}

/// `state_first`.
#[inline(never)]
pub(super) unsafe fn i83afc862278b377f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, x2, x3);
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	res = ic44e0ed7c7fc9fb6(l, lid0, live, t6);
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
pub(super) unsafe fn i83e4c1146d101f9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}

/// `src_get`.
#[inline(never)]
pub(super) unsafe fn i83f23757d3a74a3f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 40);
		let t7 = i660936b70cfa89db(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = ib3313b0e3ac56ce4(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = i31500248dace010b(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i7eaa9147392598ad(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `drop_parts_drop_items_n`.
#[inline(always)]
pub(super) unsafe fn i83f6766475c279f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_place`.
#[inline(never)]
pub(super) unsafe fn i84257535bf5bd9d4(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [[Z; 8]; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32((x1b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = mul_r(t3, x3);
	let t5 = add_r(t2, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(t1, cat_w(t6, [Z; 8]));
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
	let t10 = mul_r(t3, x3);
	let t11 = add_r(t9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(t8, cat_w(t12, [Z; 8]));
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (64u32))) { break; }
		let t14 = splat(64u32);
		let t15 = mul_r(x3, t14);
		let t16 = splat(x9);
		let t17 = add_r(t15, t16);
		let t18 = iota(x4);
		x10 = add_r(t17, t18);
		let t19 = iota(x0i);
		let t20 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = and_r(t23, t21);
		let mut t25 = [Z; 8];
		let t26 = mvn_r(t24);
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t29, 64);
			let t31 = mul_r(t3, x10);
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(((0i32) as u32));
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(((0i32) as u32));
		let t38 = cne_r(x11, t37);
		let mut t39 = [Z; 8];
		let t40 = mvn_r(t38);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = [Z; 8];
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = [Z; 8];
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = add_r(x7, x12_0);
			x15 = add_r(x8, x13_0);
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t58, 64);
			let t60 = splat(12u32);
			let t61 = i2f55bcabb67d7702(l, lid0, t51, t55, t60, t57, t59);
			let t62 = mul_r(t3, x10);
			let t63 = add_r(t61, t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = add64(t53, cat_w(t64, [Z; 8]));
			x16 = lda_u32(t65, t51);
			let t66 = ix_on(t51, t0);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68 = ix_on(t51, t0);
			let t69 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t68, 64);
			let t70 = mul_r(t3, x14);
			let t71 = add_r(t69, t70);
			let t72: [uint32x4_t; 8] = lo(t71);
			let t73 = add64(t67, cat_w(t72, [Z; 8]));
			sta_u32(t73, t51, x16);
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let mut t75 = [Z; 8];
			let t76 = and_r(t51, t74);
			let t77 = bic_r(t51, t74);
			{
				let t78 = splat(1u32);
				t75 = bsl_r(t76, t78, t75);
			}
			{
				let t79 = splat(4294967295u32);
				t75 = bsl_r(t77, t79, t75);
			}
			let t80 = ix_on(t51, t0);
			let t81 = ld_u64(x1b as *const u8, t80, 64);
			let t82 = ix_on(t51, t0);
			let t83 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t82, 64);
			let t84 = mul_r(t3, x14);
			let t85 = add_r(t83, t84);
			let t86: [uint32x4_t; 8] = lo(t85);
			let t87 = add64(t81, cat_w(t86, [Z; 8]));
			sta_u32(t87, t51, t75);
			let t88 = ix_on(t51, t0);
			let t89 = ld_u64(x1b as *const u8, t88, 64);
			let t90 = ix_on(t51, t0);
			let t91 = ld_u32((x1b).wrapping_add((48u64) as usize) as *const u8, t90, 64);
			let t92 = mul_r(t3, x14);
			let t93 = add_r(t91, t92);
			let t94: [uint32x4_t; 8] = lo(t93);
			let t95 = add64(t89, cat_w(t94, [Z; 8]));
			sta_u32(t95, t51, x15);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let t97 = and_r(t51, t96);
			if any(&t97) {
				x17 = 0u32;
				x18 = i9225d9aea2f3d601(l, lid0, t97, x0b, x0i);
				let mut t98 = t97;
				loop {
					// Lanes part: each its own rounds.
					let t99 = splat(x17);
					let t100 = clt_r(t99, x18);
					t98 = and_r(t98, t100);
					if !(any(&t98)) { break; }
					let t101 = i21aa605487e56a14(l, lid0, t98, x2);
					let t102 = splat(x17);
					let t103 = i83f23757d3a74a3f(l, lid0, t98, x0b, x0i, x16, t102);
					iaec0528b6f648116(l, lid0, t98, x2, t101, x15, x17, t103);
					let t104 = and_r(t98, live);
					let t105 = x17;
					x17 = (x17).wrapping_add(1u32);
				}
			}
		}
		x7 = add_r(x7, x12_4);
		x8 = add_r(x8, x13_4);
		x9 = (x9).wrapping_add(x5);
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i8472aaf2028e7d63(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ic1149f1f04a29b47(l, lid0, live, t4, x1, x2);
	return res;
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i8496cafe75f9d9c3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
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
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 32);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 32);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 32);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 32);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `live_row`.
#[inline(never)]
pub(super) unsafe fn i84f987be5fa321df(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i6521578ba54439a8(l, lid0, t0, t5, x3);
		x5 = idc27b2be0845a139(l, lid0, t0, x0b, x0i, (t6.as_ptr() as *const u8), 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = and_r(t0, t7);
		let mut t9: [uint32x4_t; 8] = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = i4171c57bf2190fec(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = and_r(t0, t9);
		{
			res = bsl_r(t13, x5, res);
			live = bic_r(live, t13);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t16, 64);
		}
		let t17 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_keep_inner`.
#[inline(never)]
pub(super) unsafe fn i855a94f3e3711f44(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [[Z; 8]; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = add64(x10, splat64(320u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((320u64) as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = and_r(live, t17);
		{
			live = bic_r(live, t18);
		}
		if any(&live) {
			let t19 = splat64(((arg0) as usize as u64));
			let t20 = splat((arg1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = if7427150a26a82ee(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(((arg0) as usize as u64));
			let t23 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = if7427150a26a82ee(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				// Lanes part: each its own rounds.
				let t26 = i3c6dc8bcdedbe1e6(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = and_r(t25, t28);
				if !(any(&t25)) { break; }
				let mut t29 = [Z; 8];
				let t30 = splat(x13);
				let t31 = if618bfd2adfeebd2(l, lid0, t25, x12, t30);
				let t32: [uint32x4_t; 8] = lo(t31);
				x14 = i2ea74c3d9427f759(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = and_r(t25, t34);
				if any(&t35) {
					t29 = orr_r(t29, t35);
				}
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r]));
				if any(&t36) {
					let t37: [uint32x4_t; 8] = lo(x14);
					let t38 = add64(x11, cat_w(t37, [Z; 8]));
					sta_u32(t38, t36, t33);
					let t39 = add64(x11, splat64(376u64));
					let t40: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: [uint32x4_t; 8] = lo(t41);
					let t43 = splat(8u32);
					let t44 = add_r(x14, t43);
					let t45: [uint32x4_t; 8] = lo(t44);
					let t46 = add64(x11, cat_w(t45, [Z; 8]));
					sta_u32(t46, t36, t42);
					let t47 = add64(x11, splat64(376u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t49 = cat_w(lo(x14), [Z; 8]);
					sta_u64(t47, t36, t49);
				}
				let t50 = and_r(t25, live);
				let t51 = x13;
				x13 = (x13).wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				// Lanes part: each its own rounds.
				let t53 = splat(if ((x15) < (8u32)) { u32::MAX } else { 0 });
				t52 = and_r(t52, t53);
				if !(any(&t52)) { break; }
				let t54 = add64(x10, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)));
				let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)) as u64 as usize));
				let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = and_r(t52, t58);
				{
					live = bic_r(live, t59);
				}
				let t60 = and_r(t52, live);
				let t61 = x15;
				x15 = (x15).wrapping_add(1u32);
				t52 = and_r(t52, live);
			}
			if any(&live) {
				x16 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
				let t62 = addrs_w(x16, live);
				x17 = ifa3c062e7d5a68c9(l, lid0, live, x16);
				x18 = i394eac75ede6698c(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					// Lanes part: each its own rounds.
					let t64 = splat(x20);
					let t65 = clt_r(t64, x17);
					t63 = and_r(t63, t65);
					if !(any(&t63)) { break; }
					let t66 = add64(x10, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
					let t67: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
					x21 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat(x20);
					let t69 = ie796b11575408d11(l, lid0, t63, x16, t68);
					x22 = lo(t69);
					x23 = 64u32;
					x24 = i2ea74c3d9427f759(l, lid0, t63, x11, x22);
					let t70 = add64(x11, splat64(376u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo(t72);
					let t73 = splat(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat(24u32);
					let t76 = add_r(x24, t75);
					let t77: [uint32x4_t; 8] = lo(t76);
					let t78 = add64(x11, cat_w(t77, [Z; 8]));
					let t79 = lda_u32(t78, t63);
					let t80 = splat(8u32);
					let t81 = cne_r(t79, t80);
					let t82 = and_r(t74, t81);
					let t83 = and_r(t63, t82);
					{
						x24 = bsl_r(t83, t73, x24);
					}
					let t84 = ceq_r(x24, t73);
					let t85 = cne_r(x25, t0);
					let t86 = and_r(t84, t85);
					let t87 = add_r(x25, t75);
					let t88: [uint32x4_t; 8] = lo(t87);
					let t89 = add64(x11, cat_w(t88, [Z; 8]));
					let t90 = lda_u32(t89, t63);
					let t91 = ceq_r(t90, t80);
					let t92 = and_r(t86, t91);
					let mut t93 = [Z; 8];
					let t94 = and_r(t63, t92);
					let t95 = bic_r(t63, t92);
					{
						t93 = bsl_r(t94, x25, t93);
					}
					{
						t93 = bsl_r(t95, t73, t93);
					}
					x26 = t93;
					let t96 = cne_r(x24, t73);
					let mut t97 = [Z; 8];
					let t98 = and_r(t63, t96);
					let t99 = bic_r(t63, t96);
					{
						t97 = bsl_r(t98, t0, t97);
					}
					if any(&t99) {
						let t100 = i161a2983fb23b35a(l, lid0, t99, x11);
						let t101 = cne_r(x26, t73);
						let mut t102 = [Z; 8];
						let t103 = and_r(t99, t101);
						let t104 = bic_r(t99, t101);
						{
							t102 = bsl_r(t103, t0, t102);
						}
						{
							let t105 = splat(x23);
							t102 = bsl_r(t104, t105, t102);
						}
						let t106 = add_r(t100, t102);
						t97 = bsl_r(t99, t106, t97);
					}
					x27 = t97;
					let t107 = cgt_r(x27, t0);
					let t108 = and_r(t63, t107);
					let mut t109: [uint32x4_t; 8] = t107;
					if any(&t108) {
						let t110 = add64(x11, splat64(352u64));
						let t111: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
						let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
						let t113: [uint32x4_t; 8] = lo(t112);
						let t114 = splat(384u32);
						let t115 = add_r(t114, t113);
						let t116 = add_r(t115, x27);
						let t117 = cat_w(lo(t116), [Z; 8]);
						let t118 = i877373b799177294(l, lid0, t108, arg5, 12u32, t117);
						let t119 = mvn_r(t118);
						t109 = bsl_r(t108, t119, t109);
					}
					let t120 = and_r(t63, t109);
					{
						live = bic_r(live, t120);
					}
					let t121 = and_r(t63, live);
					if any(&t121) {
						let t122 = ceq_r(x24, t73);
						let t123 = and_r(t121, t122);
						{
							i67b4a3493b17f59b(l, lid0, t123, x11);
						}
						let t124 = cne_r(x26, t73);
						let t125 = and_r(t121, t124);
						{
							let t126 = add_r(x26, t80);
							let t127: [uint32x4_t; 8] = lo(t126);
							let t128 = add64(x11, cat_w(t127, [Z; 8]));
							let t129 = lda_u32(t128, t125);
							let t130 = add64(x11, splat64(376u64));
							let t131: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
							let t132 = cat_w(lo(t129), [Z; 8]);
							sta_u64(t130, t125, t132);
						}
						let t133 = ceq_r(x24, t73);
						let t134 = ceq_r(x26, t73);
						x28 = and_r(t133, t134);
						let t135 = cne_r(x24, t73);
						let mut t136 = [Z; 8];
						let t137 = and_r(t121, t135);
						let t138 = bic_r(t121, t135);
						{
							t136 = bsl_r(t137, x24, t136);
						}
						{
							let t139 = cne_r(x26, t73);
							let mut t140 = [Z; 8];
							let t141 = and_r(t138, t139);
							let t142 = bic_r(t138, t139);
							{
								t140 = bsl_r(t141, x26, t140);
							}
							{
								let t143 = add64(x11, splat64(352u64));
								let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: [uint32x4_t; 8] = lo(t145);
								let t147 = splat(384u32);
								let t148 = add_r(t147, t146);
								t140 = bsl_r(t142, t148, t140);
							}
							t136 = bsl_r(t138, t140, t136);
						}
						x29 = t136;
						let t149 = splat(4u32);
						let t150 = add_r(x29, t149);
						let t151: [uint32x4_t; 8] = lo(t150);
						let t152 = add64(x11, cat_w(t151, [Z; 8]));
						sta_u32(t152, t121, t0);
						x30 = 0u32;
						loop {
							// Rounds of one condition: every lane goes on.
							if !(((x30) < (4u32))) { break; }
							let t153: [uint32x4_t; 8] = lo(x29);
							let t154 = add64(x11, cat_w(t153, [Z; 8]));
							let t155 = add64(t154, splat64(8u64));
							let t156 = add64(t155, splat64((((2u32).wrapping_mul(x30)) as u64)));
							let t157 = splat(((0u16) as u32));
							sta_u16(t156, t121, t157);
							let t158 = x30;
							x30 = (x30).wrapping_add(1u32);
						}
						let t159 = add_r(x29, t75);
						let t160: [uint32x4_t; 8] = lo(t159);
						let t161 = add64(x11, cat_w(t160, [Z; 8]));
						sta_u32(t161, t121, t80);
						let t162 = splat(28u32);
						let t163 = add_r(x29, t162);
						let t164: [uint32x4_t; 8] = lo(t163);
						let t165 = add64(x11, cat_w(t164, [Z; 8]));
						sta_u32(t165, t121, t0);
						x31 = 0u32;
						loop {
							// Rounds of one condition: every lane goes on.
							if !(((x31) < (8u32))) { break; }
							let t166 = add_r(x19, x21);
							let t167 = i06a91349470a5fc5(l, lid0, t121, x10, x17, x18, t166, x31);
							let t168 = i06a91349470a5fc5(l, lid0, t121, x10, x17, x18, x19, x31);
							let t169 = sub_r(t167, t168);
							let t170 = add_r(x29, t2);
							let t171 = splat((4u32).wrapping_mul(x31));
							let t172 = add_r(t170, t171);
							let t173: [uint32x4_t; 8] = lo(t172);
							let t174 = add64(x11, cat_w(t173, [Z; 8]));
							sta_u32(t174, t121, t169);
							let t175 = x31;
							x31 = (x31).wrapping_add(1u32);
						}
						let t176: [uint32x4_t; 8] = lo(x29);
						let t177 = add64(x11, cat_w(t176, [Z; 8]));
						sta_u32(t177, t121, x22);
						let t178 = and_r(t121, x28);
						{
							let t179 = splat(x23);
							let t180 = add_r(x29, t179);
							let t181 = splat(384u32);
							let t182 = sub_r(t180, t181);
							let t183 = add64(x11, splat64(352u64));
							let t184: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
							let t185 = cat_w(lo(t182), [Z; 8]);
							sta_u64(t183, t178, t185);
						}
						let t186 = ceq_r(x24, t73);
						let t187 = and_r(t121, t186);
						{
							i3cdb25f3f3ce213e(l, lid0, t187, x11, x29);
						}
						x19 = add_r(x19, x21);
					}
					let t188 = and_r(t63, live);
					let t189 = x20;
					x20 = (x20).wrapping_add(1u32);
					t63 = and_r(t63, live);
				}
			}
		}
	}
}

/// `consolidate_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn i856c810a48593a5e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i81ed83396efefcce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_word_at`.
#[inline(always)]
pub(super) unsafe fn i859f495cc828a1fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = add64(x0, x1);
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i85b6292dc5ead95c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = i1e3995083095dd67(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `phase_stats`.
#[inline(never)]
pub(super) unsafe fn i85fb3a1b42d8d193(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [[Z; 8]; 6];
	let [mut x13, mut x14, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = iota(x2i);
		let t1 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t3 = mul_r(t1, t2);
		let t4 = cge_r(x8, t3);
		if !(any(&t4)) { break; }
		let t5 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t7 = mul_r(t5, t6);
		x8 = sub_r(x8, t7);
		let t8 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = [vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))];
	let t12 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
	let t14 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	x11 = iee18d63e4ba89977(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = add_r(x10, t15);
	let t17 = splat(1024u32);
	let t18 = mul_r(t16, t17);
	let t19 = clt_r(t18, x11);
	let mut t20 = [Z; 8];
	let t21 = mvn_r(t19);
	{
		let t22 = add_r(x10, t15);
		let t23 = mul_r(t22, t17);
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(((9223372036854775807i64) as u64));
	x14 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
	let t24 = mul_r(x10, t17);
	let t25 = iota(x4);
	x15 = add_r(t24, t25);
	let mut t26 = live;
	loop {
		// Lanes part: each its own rounds.
		let t27 = clt_r(x15, x12);
		t26 = and_r(t26, t27);
		if !(any(&t26)) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 36);
		x16 = id08217066e958d43(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = [Z; 16];
		let t32 = and_r(t26, t30);
		let t33 = bic_r(t26, t30);
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = [Z; 16];
		let t36 = and_r(t26, t34);
		let t37 = bic_r(t26, t34);
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = and_r(t26, live);
		let t39 = splat(x5);
		x15 = add_r(x15, t39);
	}
	x13 = i2e2d793b10bad174(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i2e2d793b10bad174(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t40 = [Z; 8];
		let t41 = cne_r(t25, t40);
		let t42 = and_r(live, t41);
		{
			live = bic_r(live, t42);
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = mul_r(t48, x3);
			let t50 = add_r(t47, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t45, cat_w(t51, [Z; 8]));
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t55, 40);
			let t57 = mul_r(t48, x3);
			let t58 = add_r(t56, t57);
			let t59 = splat(8u32);
			let t60 = add_r(t58, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t54, cat_w(t61, [Z; 8]));
			sta_u64(t62, live, x14);
		}
	}
}

/// `phase_kill`.
#[inline(never)]
pub(super) unsafe fn i86ef5194720c2c42(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x2);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t11, 40);
	x4 = i84f987be5fa321df(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t15, 64);
	let t17 = mul_r(t5, x2);
	let t18 = add_r(t16, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(t14, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = and_r(x5, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		i271033618fbe2cdf(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = mvn_r(x5);
	let t28 = cne_r(x4, t23);
	let t29 = and_r(t27, t28);
	let t30 = and_r(live, t29);
	if any(&t30) {
		i271033618fbe2cdf(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = [Z; 8];
	let t32 = and_r(live, x5);
	let t33 = bic_r(live, x5);
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32((x1b).wrapping_add((44u64) as usize) as *const u8, t36, 64);
	let t38 = mul_r(t5, x2);
	let t39 = add_r(t37, t38);
	let t40: [uint32x4_t; 8] = lo(t39);
	let t41 = add64(t35, cat_w(t40, [Z; 8]));
	sta_u32(t41, live, t31);
}

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i877373b799177294(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ge64(splat64((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)), x2);
	let t1 = and_r(live, t0);
	{
		let t2 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = [Z; 8];
		let t5 = and_r(live, t3);
		let t6 = bic_r(live, t3);
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: [uint32x4_t; 8] = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = i39c513c2370af15b(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i8778ca5add1051d3(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x5 = (x2 & 31u32);
	x6 = (x2 >> 5);
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t0 = ic927169779220621(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t0);
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t1 = iota(x5);
		let t2 = [Z; 8];
		let t3 = ceq_r(t1, t2);
		let t4 = and_r(live, t3);
		{
			let t5: [uint32x4_t; 8] = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8.wrapping_add(((((2u32).wrapping_mul(x6)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, ((32u64) as u32));
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((((((2u32).wrapping_mul(x6)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((((((arg8.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t10: u64 = ((((((arg8.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t11 = splat64(t10);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `merge_rowsout_inner`.
#[inline(never)]
pub(super) unsafe fn i87902782e8e5e1d3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i86ef5194720c2c42(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
			id05829dc9a0ba78f(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
		}
		let t35 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i1f937ad230ade49f(l, lid0, t41, (t10.as_ptr() as *const u8), 0u32, x12);
			ie5af28445c5833c4(l, lid0, t41, x12, (t31.as_ptr() as *const u8), 0u32, (t42.as_ptr() as *const u8), 0u32, x9);
		}
	}
}

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn i885df60e8180445f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i107bf8d4a6a77064(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i887486117567ae7f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = id495752ca59917b2(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = id495752ca59917b2(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `rr_sym_value`.
#[inline(never)]
pub(super) unsafe fn i88a389af1c06711e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i02002c7a33a06b8c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64(t0, splat64(4u64));
	let t2 = add64((*x0)[2], t1);
	res = lda_u32(t2, live);
	return res;
}

/// `ord_place_pass`.
#[inline(never)]
pub(super) unsafe fn i88cdb09171a18ce2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, x2, x4, x5);
	x9 = i7576c41317915b29(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x7);
	let t2 = add_r(x8, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x3, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(x1, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = i7a6e632aed4bf73c(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = mul_r(t0, t9);
	let t11 = add_r(x9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(x3, cat_w(t12, [Z; 8]));
	sta_u32(t13, live, t5);
}

/// `merge_pscan_inner`.
#[inline(never)]
pub(super) unsafe fn i8a8cabf08c52e619(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(((arg0) as usize as u64));
	let t27 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t30 = ia870210322eed996(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t22.as_ptr() as *const u8), 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t28, t29, t33);
	ib65a609eac2f1a1b(l, lid0, (t22.as_ptr() as *const u8), 0u32, x17, x9, x10, arg8, arg5);
	i24d8d2a330e005be(l, lid0, (t22.as_ptr() as *const u8), 0u32, (t34.as_ptr() as *const u8), 0u32, x9, x10, arg8_x7);
}

/// `stat_max`.
#[inline(always)]
pub(super) unsafe fn i8ade7bc3d5575d9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10)));
	let t1 = splat(1u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(24u32);
	res = mul_r(t3, t2);
	return res;
}

/// `order_seal_inner`.
#[inline(never)]
pub(super) unsafe fn i8afeedcfdb2857a3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [[Z; 8]; 4];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = iota(0u32);
		let t12 = ix_on(live, t11);
		x10_100 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(100) as *const u8, t12, 128);
		let t13 = ix_on(live, t11);
		x10_112 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112) as *const u8, t13, 128);
		let t14 = splat64(((arg0) as usize as u64));
		let t15 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t14, t15);
		let t16 = addrs_w(x11, live);
		let t17 = splat(384u32);
		let t18 = sub_r(x10_112, t17);
		let t19 = add64(x11, splat64(352u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t16[j].wrapping_add((352u64) as u64 as usize));
		let t21 = cat_w(lo(t18), [Z; 8]);
		sta_u64(t19, live, t21);
		i3cdb25f3f3ce213e(l, lid0, live, x11, x10_100);
	}
}

/// `consolidate_open_items_n`.
#[inline(always)]
pub(super) unsafe fn i8b274ded068d9778(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

