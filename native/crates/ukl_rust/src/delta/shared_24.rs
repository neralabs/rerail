//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_count_inner`.
pub(super) unsafe fn i753d455ac501f6fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z2; 2];
	let [mut x14, mut x15] = [Z4; 2];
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 11u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z2;
			x13 = t17;
			let t18 = iec62c99b447070c7(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20 = cne_r(t18, t19);
			let t21 = live & t20;
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = ib22974c45b223b2c(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = ib22974c45b223b2c(l, lid0, t21, t24, t25, t0, t26);
				let t27 = ic2501c0538e846b5(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = words2(t21);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i57f635dfcafdb72d(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30 = cne_r(x17, t19);
					t29 = t29 & t30;
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = i0384e824da11eec9(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						t33 = bsl_r(t34, t26, t33);
					}
					{
						t33 = bsl_r(t35, t17, t33);
					}
					let t36 = x13 + t33;
					x13 = bsl_r(t29, t36, x13);
					let t37 = t29 & live;
					x17 = i57f635dfcafdb72d(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
			let t39 = words2(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `k0_lit`.
pub(super) unsafe fn i75803de1237530d7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x8: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x5);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t1 = splat(25u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = (*x0)[23];
		let t5 = i77fb611ef62ff32c(l, lid0, t3, &mut (*x0), x1b, x1i, x2, x3, x4, t4, x5, &mut (*x7));
		res = bsl_r(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = splat(26u32);
		let t7 = ceq_r(x9, t6);
		let t8 = live & t7;
		if any(&t8) {
			x10 = i860bfbfeb8515542(l, lid0, t8, &mut (*x0), x5, 33u32);
			let t9 = ceq_r(x10, t0);
			let t10 = t8 & t9;
			if any(&t10) {
				let mut t11 = t10;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t11, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t12 = splat(9u32);
					res = bsl_r(t11, t12, res);
					live = live & !t11;
					t11 = t11 & live;
					if any(&t11) {
						let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t11 = t11 & t13;
					}
					if !any(&t11) { break; }
				}
			}
			let t14 = t8 & live;
			if any(&t14) {
				let t15 = i99a4191c8c8b927e(l, lid0, t14, &mut (*x0), x10);
				let t16 = cne_r(t15, t1);
				let t17 = t14 & t16;
				if any(&t17) {
					let mut t18 = t17;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t18, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t19 = splat(10u32);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
						t18 = t18 & live;
						if any(&t18) {
							let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t18 = t18 & t20;
						}
						if !any(&t18) { break; }
					}
				}
				let t21 = t14 & live;
				if any(&t21) {
					let t22 = (*x0)[24];
					let t23 = i77fb611ef62ff32c(l, lid0, t21, &mut (*x0), x1b, x1i, x2, x3, x4, t22, x10, &mut (*x7));
					res = bsl_r(t21, t23, res);
					live = live & !t21;
				}
			}
		}
		if any(&live) {
			let t24 = splat(27u32);
			let t25 = cne_r(x9, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t27, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t28 = splat(13u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				x11 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 35u32);
				let t30 = ceq_r(x11, t0);
				let t31 = live & t30;
				if any(&t31) {
					let mut t32 = t31;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t32, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t33 = splat(11u32);
						res = bsl_r(t32, t33, res);
						live = live & !t32;
						t32 = t32 & live;
						if any(&t32) {
							let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t32 = t32 & t34;
						}
						if !any(&t32) { break; }
					}
				}
				if any(&live) {
					x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 34u32);
					x13 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 36u32);
					let t35 = ceq_r(x13, t0);
					let mut t36 = Z2;
					let t37 = live & t35;
					let t38 = live & !t35;
					{
						let t39 = Z2;
						t36 = bsl_r(t37, t39, t36);
					}
					if any(&t38) {
						let t40 = i99a4191c8c8b927e(l, lid0, t38, &mut (*x0), x13);
						t36 = bsl_r(t38, t40, t36);
					}
					x14 = t36;
					let t41 = ceq_r(x12, t0);
					let mut t42 = Z2;
					let t43 = live & t41;
					let t44 = live & !t41;
					{
						let t45 = Z2;
						t42 = bsl_r(t43, t45, t42);
					}
					if any(&t44) {
						let t46 = i99a4191c8c8b927e(l, lid0, t44, &mut (*x0), x12);
						t42 = bsl_r(t44, t46, t42);
					}
					x15 = t42;
					let t47 = splat(35u32);
					let t48 = ceq_r(x14, t47);
					let t49 = ceq_r(x15, t47);
					let t50 = t48 | t49;
					let t51 = live & t50;
					if any(&t51) {
						let t52 = ide7203f96e6b3b64(l, lid0, t51, &mut (*x0), x11);
						let t53 = ne64(t52, (*x0)[27]);
						let t54 = t51 & t53;
						if any(&t54) {
							let mut t55 = t54;
							loop {
								let t56 = ceq_r(x14, t47);
								let mut t57 = Z2;
								let t58 = t55 & t56;
								let t59 = t55 & !t56;
								{
									t57 = bsl_r(t58, x13, t57);
								}
								{
									t57 = bsl_r(t59, x12, t57);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t55, t57, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t60 = splat(20u32);
								res = bsl_r(t55, t60, res);
								live = live & !t55;
								t55 = t55 & live;
								if any(&t55) {
									let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t55 = t55 & t61;
								}
								if !any(&t55) { break; }
							}
						}
						let t62 = t51 & live;
						if any(&t62) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t62, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t62, t0, res);
							live = live & !t62;
						}
					}
					if any(&live) {
						let t63 = splat(31u32);
						let t64 = ceq_r(x14, t63);
						let t65 = splat(32u32);
						let t66 = ceq_r(x14, t65);
						let t67 = t64 | t66;
						let t68 = live & t67;
						let mut t69: R<2> = t67;
						if any(&t68) {
							let t70 = ide7203f96e6b3b64(l, lid0, t68, &mut (*x0), x11);
							let t71 = eq64(t70, (*x0)[27]);
							t69 = bsl_r(t68, t71, t69);
						}
						let t72 = live & t69;
						if any(&t72) {
							let t73 = ceq_r(x12, t0);
							let t74 = t72 & t73;
							if any(&t74) {
								let mut t75 = t74;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t75, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t76 = splat(12u32);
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
							let t78 = t72 & live;
							if any(&t78) {
								let t79 = ceq_r(x14, t63);
								let t80 = t78 & t79;
								if any(&t80) {
									x16 = i860bfbfeb8515542(l, lid0, t80, &mut (*x0), x13, 39u32);
									let t81 = ceq_r(x16, t0);
									let t82 = t80 & t81;
									if any(&t82) {
										let mut t83 = t82;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t83, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t84 = splat(16u32);
											res = bsl_r(t83, t84, res);
											live = live & !t83;
											t83 = t83 & live;
											if any(&t83) {
												let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t83 = t83 & t85;
											}
											if !any(&t83) { break; }
										}
									}
									let t86 = t80 & live;
									if any(&t86) {
										let t87 = sx64(x3);
										let t88 = sx64(x4);
										let t89 = ide7203f96e6b3b64(l, lid0, t86, &mut (*x0), x16);
										let t90 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t86, x1b, x1i, 1u32, (*x0)[22], t90, t87, t88, (*x0)[26], t89);
										x17 = i860bfbfeb8515542(l, lid0, t86, &mut (*x0), x13, 30u32);
										let t91 = cne_r(x17, t0);
										let t92 = t86 & t91;
										if any(&t92) {
											let mut t93 = t92;
											loop {
												x18 = i8e88928ebc58f560(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t94 = cne_r(x18, t0);
												let t95 = t93 & t94;
												{
													res = bsl_r(t95, x18, res);
													live = live & !t95;
												}
												t93 = t93 & live;
												if any(&t93) {
													let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t93 = t93 & t96;
												}
												if !any(&t93) { break; }
											}
										}
									}
								}
								let t97 = t78 & !t79;
								if any(&t97) {
									x19 = i860bfbfeb8515542(l, lid0, t97, &mut (*x0), x13, 35u32);
									let t98 = ceq_r(x19, t0);
									let t99 = t97 & t98;
									if any(&t99) {
										let mut t100 = t99;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t100, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t101 = splat(17u32);
											res = bsl_r(t100, t101, res);
											live = live & !t100;
											t100 = t100 & live;
											if any(&t100) {
												let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t100 = t100 & t102;
											}
											if !any(&t100) { break; }
										}
									}
									let t103 = t97 & live;
									if any(&t103) {
										let t104 = sx64(x3);
										let t105 = sx64(x4);
										let t106 = ide7203f96e6b3b64(l, lid0, t103, &mut (*x0), x19);
										let t107 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t103, x1b, x1i, 1u32, (*x0)[22], t107, t104, t105, (*x0)[26], t106);
										x20 = 0u32;
										let mut t108 = t103;
										loop {
											let t109 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t108 = t108 & t109;
											if !any(&t108) { break; }
											let t110: u32;
											if ((x20) == (0u32)) {
												t110 = 34u32;
											} else {
												t110 = 36u32;
											}
											x21 = i860bfbfeb8515542(l, lid0, t108, &mut (*x0), x13, t110);
											let t111 = ceq_r(x21, t0);
											let t112 = t108 & t111;
											if any(&t112) {
												let mut t113 = t112;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t113, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t114 = splat(18u32);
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
											let t116 = t108 & live;
											if any(&t116) {
												let t117 = sx64(x3);
												let t118 = sx64(x4);
												let t119 = cat_w(lo(x2), Z2);
												let t120 = splat64((x20 as i64) as u64);
												let t121 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t116, x1b, x1i, 2u32, (*x0)[22], t119, t117, t118, t120, t121);
												let mut t122 = t116;
												loop {
													x22 = i31473e0e80c748a9(l, lid0, t122, &mut (*x0), x1b, x1i, x21, &mut (*x7));
													let t123 = cne_r(x22, t0);
													let t124 = t122 & t123;
													{
														res = bsl_r(t124, x22, res);
														live = live & !t124;
													}
													t122 = t122 & live;
													if any(&t122) {
														let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t122 = t122 & t125;
													}
													if !any(&t122) { break; }
												}
											}
											let t126 = t108 & live;
											let t127 = x20;
											x20 = x20.wrapping_add(1u32);
											t108 = t108 & live;
										}
									}
								}
								let t128 = t78 & live;
								if any(&t128) {
									let t129 = sx64(x3);
									let t130 = sx64(x4);
									let t131 = cat_w(lo(x2), Z2);
									let t132 = splat64(((-1i32) as i64) as u64);
									let t133 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t128, x1b, x1i, 2u32, (*x0)[22], t131, t129, t130, t132, t133);
									let t134 = i31473e0e80c748a9(l, lid0, t128, &mut (*x0), x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t128, t134, res);
									live = live & !t128;
								}
							}
						}
						if any(&live) {
							let t135 = sx64(x3);
							let t136 = sx64(x4);
							let t137 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x11);
							let t138 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t138, t135, t136, (*x0)[25], t137);
							x23 = 0u32;
							let mut t139 = live;
							loop {
								let t140 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t139 = t139 & t140;
								if !any(&t139) { break; }
								let t141: R<2>;
								if ((x23) == (0u32)) {
									t141 = x12;
								} else {
									t141 = x13;
								}
								x24 = t141;
								let t142 = ceq_r(x24, t0);
								let t143 = t139 & t142;
								if any(&t143) {
									let mut t144 = t143;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t144, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t145 = splat(12u32);
										res = bsl_r(t144, t145, res);
										live = live & !t144;
										t144 = t144 & live;
										if any(&t144) {
											let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t144 = t144 & t146;
										}
										if !any(&t144) { break; }
									}
								}
								let t147 = t139 & live;
								if any(&t147) {
									let t148 = sx64(x3);
									let t149 = sx64(x4);
									let t150 = cat_w(lo(x2), Z2);
									let t151 = splat64((x23 as i64) as u64);
									let t152 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t147, x1b, x1i, 2u32, (*x0)[22], t150, t148, t149, t151, t152);
									let mut t153 = t147;
									loop {
										x25 = i31473e0e80c748a9(l, lid0, t153, &mut (*x0), x1b, x1i, x24, &mut (*x7));
										let t154 = cne_r(x25, t0);
										let t155 = t153 & t154;
										{
											res = bsl_r(t155, x25, res);
											live = live & !t155;
										}
										t153 = t153 & live;
										if any(&t153) {
											let t156 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t153 = t153 & t156;
										}
										if !any(&t153) { break; }
									}
								}
								let t157 = t139 & live;
								let t158 = x23;
								x23 = x23.wrapping_add(1u32);
								t139 = t139 & live;
							}
							if any(&live) {
								res = bsl_r(live, t0, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i75e0822080ef6781(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i155e2e3d3c310fd2(l, lid0, live, x0);
	let t1 = i30fbe18febf78706(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
pub(super) unsafe fn i75f2702f3a48ee43(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let [mut x3, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x2 - t0;
	let t2 = x2;
	x2 = t1;
	let t3 = Z2;
	let t4 = ceq_r(x2, t3);
	let t5 = live & t4;
	{
		res = bsl_r(t5, t3, res);
		live = live & !t5;
	}
	if any(&live) {
		let t6 = iota(x1i);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x1b as *const u8, t7, 8);
		let t9 = splat(8u32);
		let t10 = t9 * x2;
		let t11 = t8 + t10;
		let t12 = ix_on(live, t11);
		x3 = ld_u64(x0 as *const u8, t12, 1);
		x4 = t3;
		let mut t13 = live;
		let mut t14 = Z2;
		loop {
			let t15 = splat(if true { u32::MAX } else { 0 });
			t13 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t13[r], t14[r]), t15[r])));
			if !any(&t13) { break; }
			let t16 = splat(4294967295u32);
			x5 = t16;
			x6 = 1u32;
			loop {
				if !(x6 <= 2u32) { break; }
				let t17 = splat(2u32);
				let t18 = t17 * x4;
				let t19 = splat(x6);
				let t20 = t18 + t19;
				x7 = t17 * t20;
				let t21 = clt_r(x7, x2);
				let t22 = t13 & t21;
				let mut t23: R<2> = t21;
				if any(&t22) {
					let t24 = ceq_r(x5, t16);
					let t25 = t22 & !t24;
					let mut t26: R<2> = t24;
					if any(&t25) {
						let t27 = ix_on(t25, t6);
						let t28 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t27, 8);
						let t29 = ix_on(t25, t6);
						let t30 = ld_u32(x1b as *const u8, t29, 8);
						let t31 = t9 * x7;
						let t32 = t30 + t31;
						let t33 = ix_on(t25, t32);
						let t34 = ld_u64(x0 as *const u8, t33, 1);
						let t35 = ix_on(t25, t6);
						let t36 = ld_u32(x1b as *const u8, t35, 8);
						let t37 = t9 * x5;
						let t38 = t36 + t37;
						let t39 = ix_on(t25, t38);
						let t40 = ld_u64(x0 as *const u8, t39, 1);
						let t41: R<2>;
						let t42 = bits(&t25);
						if t42.count_ones() <= 2 {
							let t43 = words2(t28);
							let t44 = words4(t34);
							let t45 = words4(t40);
							let mut t46 = [0u32; 8];
							let mut t47 = t42;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i088676441a878bd2(l, lid0, splat(u32::MAX), t43[j], ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
								t46[j] = if t48 { u32::MAX } else { 0 };
							}
							t41 = regs2(t46);
						} else {
							t41 = i1a17f54535bbaa2f(l, lid0, t25, t28, t34, t40);
						}
						t26 = bsl_r(t25, t41, t26);
					}
					t23 = bsl_r(t22, t26, t23);
				}
				let t49 = t13 & t23;
				{
					x5 = bsl_r(t49, x7, x5);
				}
				let t50 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t51 = ceq_r(x5, t16);
			let t52 = t13 & !t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54 = ix_on(t52, t6);
				let t55 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t54, 8);
				let t56 = ix_on(t52, t6);
				let t57 = ld_u32(x1b as *const u8, t56, 8);
				let t58 = t9 * x5;
				let t59 = t57 + t58;
				let t60 = ix_on(t52, t59);
				let t61 = ld_u64(x0 as *const u8, t60, 1);
				let t62: R<2>;
				let t63 = bits(&t52);
				if t63.count_ones() <= 2 {
					let t64 = words2(t55);
					let t65 = words4(t61);
					let t66 = words4(x3);
					let mut t67 = [0u32; 8];
					let mut t68 = t63;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i088676441a878bd2(l, lid0, splat(u32::MAX), t64[j], ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64);
						t67[j] = if t69 { u32::MAX } else { 0 };
					}
					t62 = regs2(t67);
				} else {
					t62 = i1a17f54535bbaa2f(l, lid0, t52, t55, t61, x3);
				}
				let t70 = !t62;
				t53 = bsl_r(t52, t70, t53);
			}
			let t71 = t13 & t53;
			if any(&t71) {
				t14 = t14 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
			if any(&t72) {
				let t73 = ix_on(t72, t6);
				let t74 = ld_u32(x1b as *const u8, t73, 8);
				let t75 = t9 * x5;
				let t76 = t74 + t75;
				let t77 = ix_on(t72, t76);
				let t78 = ld_u64(x0 as *const u8, t77, 1);
				let t79 = ix_on(t72, t6);
				let t80 = ld_u32(x1b as *const u8, t79, 8);
				let t81 = splat(2u32);
				let t82 = t81 * x4;
				let t83 = t9 * t82;
				let t84 = t80 + t83;
				let t85 = words2(t84);
				stj_u64(t72, t78, |j| (x0 as *mut u8).add(t85[j] as usize * 1));
				let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				x4 = bsl_r(t72, t86, x4);
				let t87 = x5 + t0;
				let t88 = clt_r(t87, x2);
				let t89 = t72 & t88;
				let mut t90: R<2> = t88;
				if any(&t89) {
					let t91 = ix_on(t89, t6);
					let t92 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t91, 8);
					let t93 = ix_on(t89, t6);
					let t94 = ld_u32(x1b as *const u8, t93, 8);
					let t95 = x5 + t0;
					let t96 = t9 * t95;
					let t97 = t94 + t96;
					let t98 = ix_on(t89, t97);
					let t99 = ld_u64(x0 as *const u8, t98, 1);
					let t100: R<2>;
					let t101 = bits(&t89);
					if t101.count_ones() <= 2 {
						let t102 = words2(t92);
						let t103 = words4(t99);
						let t104 = words4(x3);
						let mut t105 = [0u32; 8];
						let mut t106 = t101;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i088676441a878bd2(l, lid0, splat(u32::MAX), t102[j], ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64, ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64);
							t105[j] = if t107 { u32::MAX } else { 0 };
						}
						t100 = regs2(t105);
					} else {
						t100 = i1a17f54535bbaa2f(l, lid0, t89, t92, t99, x3);
					}
					t90 = bsl_r(t89, t100, t90);
				}
				let t108 = t72 & t90;
				if any(&t108) {
					let t109 = ix_on(t108, t6);
					let t110 = ld_u32(x1b as *const u8, t109, 8);
					let t111 = x5 + t0;
					let t112 = t9 * t111;
					let t113 = t110 + t112;
					let t114 = ix_on(t108, t113);
					x8 = ld_u64(x0 as *const u8, t114, 1);
					let t115 = ix_on(t108, t6);
					let t116 = ld_u32(x1b as *const u8, t115, 8);
					let t117 = x5 + t0;
					let t118 = t9 * t117;
					let t119 = t116 + t118;
					let t120 = words2(t119);
					stj_u64(t108, x3, |j| (x0 as *mut u8).add(t120[j] as usize * 1));
					x3 = bsl_w(t108, x8, x3);
				}
			}
			let t121: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t13[r], live[r]), t14[r])));
		}
		let t122 = ix_on(live, t6);
		let t123 = ld_u32(x1b as *const u8, t122, 8);
		let t124 = splat(2u32);
		let t125 = t124 * x4;
		let t126 = t9 * t125;
		let t127 = t123 + t126;
		let t128 = words2(t127);
		stj_u64(live, x3, |j| (x0 as *mut u8).add(t128[j] as usize * 1));
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `ch_kf`.
pub(super) unsafe fn i75f67c85c0cc976a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn i7628bb1e317619ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i767fbd2cdd00b70c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
pub(super) unsafe fn i76832db87f7c5878(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i769624db7d0884ff(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `ungiven_one`.
pub(super) unsafe fn i76ba62ef6f89f1f9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i595b1e5e251a40d0(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = ia4c7ba2e38eb0621(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `po_keyed`.
pub(super) unsafe fn i7736f6dab0564665(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	x4 = ib7524483d4d3c9fb(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	{
		let t9 = splat(2u32);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		x5 = 0u32;
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x1b as *const u8, t10, 128);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x4);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], 12u32);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i1d6107b802806e0e(l, lid0, live, t11, x4, 12u32);
		}
		x6 = t12;
		let mut t19 = live;
		loop {
			let t20 = splat(x5);
			let t21 = clt_r(t20, x6);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = ix_on(t19, t0);
			let t23 = ld_u64(x1b as *const u8, t22, 128);
			let t24: R<4>;
			let t25 = bits(&t19);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x4);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x5);
					let t31: u64 = t30 as u64;
					t28[j] = t31 as u32;
					t28[8 + j] = (t31 >> 32) as u32;
				}
				t24 = regs4(t28);
			} else {
				let t32 = splat(x5);
				t24 = i7210498683b14960(l, lid0, t19, t23, x4, t32);
			}
			let t33 = ia0daabd5d1522c3f(l, lid0, t19, x0, x1b, x1i, t24, x3);
			let t34 = !t33;
			let t35 = t19 & t34;
			{
				let t36 = Z2;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t19 & live;
			let t38 = x5;
			x5 = x5.wrapping_add(1u32);
			t19 = t19 & live;
		}
		if any(&live) {
			let t39 = splat(1u32);
			res = bsl_r(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `src_of`.
pub(super) unsafe fn i7761051ecbad1227(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ief9a5e5d927dcf60(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i77af2356d3756bb7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `st_key_ar`.
pub(super) unsafe fn i77d7cf80b0d45d07(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i39bde8eeb991a296(l, lid0, live, x0, x1);
	let t1 = ifa672fa33a2f1002(l, lid0, live, x0, x1);
	let t2: u32;
	if t1 {
		t2 = 1u32;
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `po_own`.
pub(super) unsafe fn i77d86b25f7fd4c21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x9] = [Z2; 4];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t1, 128);
	let t3 = splat(48u32);
	x3 = t2 + t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x1b as *const u8, t4, 128);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 128);
	let t8 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t7, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t9 = x1b.wrapping_add(72u64 as usize);
	i808c742637b2f003(l, lid0, live, x0, t5, t9, x1i, t8, &mut x4, &mut x5);
	x6 = lo(x4);
	x7 = lo(x5);
	x8 = 0u32;
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x1b as *const u8, t10, 128);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t12, 128);
	let t14 = splat(24u32);
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x9 = lda_u32(t17, live);
	let mut t18 = live;
	loop {
		let t19 = splat(x8);
		let t20 = clt_r(t19, x9);
		t18 = t18 & t20;
		if !any(&t18) { break; }
		let t21 = ix_on(t18, t0);
		let t22 = ld_u64(x1b as *const u8, t21, 128);
		let t23 = splat(16u32);
		let t24 = x3 + t23;
		let t25: R<2> = lo(t24);
		let t26 = t22 + cat_w(t25, Z2);
		let t27 = lda_u32(t26, t18);
		let t28 = ceq_r(t27, x6);
		let t29 = ix_on(t18, t0);
		let t30 = ld_u64(x1b as *const u8, t29, 128);
		let t31 = splat(20u32);
		let t32 = x3 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t30 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, t18);
		let t36 = ceq_r(t35, x7);
		let t37 = t28 & t36;
		let t38 = t18 & t37;
		if any(&t38) {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u64(x1b as *const u8, t39, 128);
			let t41 = splat(12u32);
			let t42 = x3 + t41;
			let t43: R<2> = lo(t42);
			let t44 = t40 + cat_w(t43, Z2);
			let t45 = lda_u32(t44, t38);
			let t46 = splat(268435456u32);
			let t47 = t45 & t46;
			let t48 = Z2;
			let t49 = cne_r(t47, t48);
			res = bsl_r(t38, t49, res);
			live = live & !t38;
		}
		let t50 = t18 & live;
		if any(&t50) {
			let t51 = ix_on(t50, t0);
			let t52 = ld_u64(x1b as *const u8, t51, 128);
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = words4(t52);
				let t56 = words2(x3);
				let mut t57 = [0u32; 8];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = if14152933540cd73(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j]);
					t57[j] = t59;
				}
				t53 = regs2(t57);
			} else {
				t53 = i7070d7e2f660838b(l, lid0, t50, t52, x3);
			}
			x3 = t53;
		}
		let t60 = t18 & live;
		let t61 = x8;
		x8 = x8.wrapping_add(1u32);
		t18 = t18 & live;
	}
	if any(&live) {
		let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t62, res);
		live = live & !live;
	}
	res
}

/// `k0_atom`.
pub(super) unsafe fn i77fb611ef62ff32c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i84d31ea10e7221d1(l, lid0, t0, &mut (*x0), x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x9, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x9, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = sx64(x4);
		let t7 = cat_w(lo(x2), Z2);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t7, t5, t6, x5, x8);
		x10 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x6, 30u32);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x10, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			t10 = bsl_r(t11, t8, t10);
		}
		if any(&t12) {
			let t13 = i8e88928ebc58f560(l, lid0, t12, &mut (*x0), x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t10 = bsl_r(t12, t13, t10);
		}
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `st_side`.
pub(super) unsafe fn i781c451ddbdf025e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t6 = splat(255u32);
	res = t5 & t6;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i783b7f0ee032e565(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = i7f1a38ec8da207b9(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9 = clt_r(t8, x5);
			let t10 = t9 & t1;
			if !any(&t10) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = lo(t13);
			let t15 = shl64(cat_w(t14, Z2), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = bsl_w(t1, t16, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<4>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = words4(x1);
					let t20 = words4(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = regs4(t21);
				} else {
					t17 = i0a4e63736ece0b4f(l, lid0, t1, x1, x2);
				}
				x1 = bsl_w(t1, t17, x1);
				x2 = bsl_w(t1, t0, x2);
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i0a4e63736ece0b4f(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t27);
	return res;
}

/// `wave_retract_write_inner`.
pub(super) unsafe fn i7852c3c1b11e3e67(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26: [R<4>; 16] = [Z4; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 10];
	let [mut x25, mut x28] = [Z4; 2];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = ic2857a3e659cefad(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(4 * r))));
		} else {
			let mut t13 = Z2;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19 = ceq_r(x15, t18);
		let t20 = splat(268435455u32);
		let t21 = ceq_r(x16, t20);
		let t22 = t19 | t21;
		let t23 = live & t22;
		{
			live = live & !t23;
		}
		if any(&live) {
			let t24: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(4 * r))));
			} else {
				let mut t26 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(4 * r))));
			} else {
				let mut t33 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = iac98e9ce7091c25a(l, lid0, live, t38, x18, 2u32);
			let t39: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(4 * r))));
			} else {
				let mut t41 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = iac98e9ce7091c25a(l, lid0, live, t46, x18, 1u32);
			x22 = ib83cb564d102eddc(l, lid0, live, x17);
			x23 = ia7a2c4b5a3498501(l, lid0, live, x17);
			let t47 = splat(7u32);
			let t48 = ceq_r(x17, t47);
			let mut t49 = Z2;
			let t50 = live & t48;
			let t51 = live & !t48;
			if any(&t50) {
				let t52: R<2>;
				if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
					let t53 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(4 * r))));
				} else {
					let mut t54 = Z2;
					if ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
						let t55 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
						let t56 = (8u32.wrapping_mul(4u32) as usize) * 1;
						t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
					} else {
						let t57: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
						let t58 = ix_on(t50, t57);
						t54 = ld_u32(x12 as *const u8, t58, 1);
					}
					t52 = t54;
				}
				t49 = bsl_r(t50, t52, t49);
			}
			{
				t49 = bsl_r(t51, x16, t49);
			}
			x24 = t49;
			let t59 = ceq_r(x24, t20);
			let t60 = live & t59;
			{
				live = live & !t60;
			}
			if any(&live) {
				let t61 = splat(2u32);
				let t62 = t61 + x15;
				let t63 = ix_on(live, t62);
				let t64 = arg1 as *const u32;
				let mut t65 = Z2;
				let t66 = words2(t63);
				t65 = ldj_u32(|j| t64.add(t66[j] as usize) as *const u8);
				let t67 = splat64(arg0 as usize as u64);
				x25 = i09ae6b003498f218(l, lid0, live, t67, t65);
				let t68 = addrs_w(x25, live);
				x27 = 0u32;
				let mut t69 = live;
				loop {
					let t70 = splat(x27);
					let t71 = clt_r(t70, x21);
					t69 = t69 & t71;
					if !any(&t69) { break; }
					let t72 = splat64(arg0 as usize as u64);
					let t73 = splat(x27);
					x28 = ia4c7ba2e38eb0621(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75 = clt_r(t74, x21);
					let t76 = t69 & t75;
					{
						let t77 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
						x26[t77] = bsl_w(t76, x28, x26[t77]);
					}
					let t78 = t69 & x22;
					{
						let t79 = bits(&t78);
						if t79.count_ones() <= 2 {
							let t80 = words4(x25);
							let t81 = words2(x16);
							let t82 = words4(x28);
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j], x27, ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64);
							}
						} else {
							let t84 = splat(x27);
							i7c9459bd73b0d288(l, lid0, t78, x25, x16, t84, x28);
						}
					}
					let t85 = t69 & x23;
					if any(&t85) {
						let t86 = splat(x27.wrapping_add(1u32));
						let t87 = ceq_r(t86, x21);
						let mut t88 = Z4;
						let t89 = t85 & t87;
						let t90 = t85 & !t87;
						if any(&t89) {
							let t91: R<2>;
							if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
								let t92 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
								t91 = R(core::array::from_fn(|r| vld1q_u32((t92 as *const u32).add(4 * r))));
							} else {
								let mut t93 = Z2;
								if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
									let t94 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
									let t95 = (8u32.wrapping_mul(4u32) as usize) * 1;
									t93 = ldj_u32(|j| t94.add(j * t95) as *const u8);
								} else {
									let t96: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
									let t97 = ix_on(t89, t96);
									t93 = ld_u32(x12 as *const u8, t97, 1);
								}
								t91 = t93;
							}
							let t98 = t18 - t91;
							let t99 = cat_w(lo(t98), Z2);
							t88 = bsl_w(t89, t99, t88);
						}
						{
							t88 = bsl_w(t90, x28, t88);
						}
						let t100 = bits(&t85);
						if t100.count_ones() <= 2 {
							let t101 = words4(x25);
							let t102 = words2(x24);
							let t103 = words4(t88);
							let mut t104 = t100;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j], x27, ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64);
							}
						} else {
							let t105 = splat(x27);
							i7c9459bd73b0d288(l, lid0, t85, x25, x24, t105, t88);
						}
					}
					let t106 = t69 & live;
					let t107 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t108 = live & x22;
				{
					let t109 = splat((-1i32) as u32);
					ifdb3816370b19eb4(l, lid0, t108, x25, x16, t109);
				}
				let t110 = live & x23;
				{
					let t111 = splat(1i32 as u32);
					ifdb3816370b19eb4(l, lid0, t110, x25, x24, t111);
				}
				if ((x14) != (4u32)) {
					return;
				}
				let t112 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t113 = ibd9704073a446717(l, lid0, live, arg1, x12, t112, 2u32, x13, x14, 0u64 as u64 as usize as *const u8);
				let t114 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t115 = splat(1u32);
				let t116 = x21 - t115;
				let t117: R<2> = R(core::array::from_fn(|r| vshlq_u32(x15[r], vdupq_n_s32((28u32 & 31) as i32))));
				let t118 = x24 + t115;
				let t119 = t117 | t118;
				let t120 = splat64(t114 as usize as u64);
				let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				let t122 = t113.as_ptr();
				i2651689243cb0d4d(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
				let mut t123 = Z2;
				let t124 = live & x23;
				let t125 = live & !x23;
				{
					let t126 = splat(4u32);
					t123 = bsl_r(t124, t126, t123);
				}
				{
					let t127 = splat(3u32);
					t123 = bsl_r(t125, t127, t123);
				}
				let t128: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t129 = words2(t128);
				stj_u32(live, t123, |j| (x12 as *mut u8).add(t129[j] as usize * 1));
				let t130 = live & x23;
				{
					let t131: R<4>;
					let t132 = bits(&t130);
					if t132.count_ones() <= 2 {
						let mut t133 = [0u32; 16];
						let mut t134 = t132;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t136: u64 = t135 as usize as u64;
							t133[j] = t136 as u32;
							t133[8 + j] = (t136 >> 32) as u32;
						}
						t131 = regs4(t133);
					} else {
						let t137 = if760e5411abc21d8(l, lid0, t130, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t131 = splat64(t137 as usize as u64);
					}
					let t138 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
					i2889758599c467db(l, lid0, t130, t131, t138, x15, x25, x24);
				}
			}
		}
	}
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn i7854d5b16008f027(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t1 = x1 + t0;
	let t2 = splat(2u32);
	let t3 = t1 - t2;
	let t4: R<2> = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i78caf5aac05a73b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `po_admitted`.
pub(super) unsafe fn i7908f16e65b14710(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7 = [[0u8; 208]; 8];
	let [mut x8, mut x11, mut x12, mut x13] = [Z2; 4];
	let [mut x4, mut x5, mut x6, mut x9, mut x10] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i927a36f96db8a3c6(l, lid0, live, x0, x1b, x1i, x2, x3);
	let t1 = live & t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let mut t3 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
		if !(((a0) == (4294967295u32))) {
			let t4 = i60f1dc78cb417d69(l, lid0, live, x0, x1b, x1i, x2);
			t3 = !t4;
		}
		let t5 = live & t3;
		{
			let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			x4 = iecaf5ad5d1874416(l, lid0, live, x0, x1b, x1i, x2);
			let t7 = iota(x1i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x1b as *const u8, t8, 128);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, 22u32);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = regs4(t13);
			} else {
				t10 = i655228825d41843c(l, lid0, live, t9, 22u32);
			}
			x5 = t10;
			let t17 = ix_on(live, t7);
			let t18 = ld_u64(x1b as *const u8, t17, 128);
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words4(t18);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 23u32);
					let t25: u64 = t24 as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				t19 = i655228825d41843c(l, lid0, live, t18, 23u32);
			}
			x6 = t19;
			let t26 = ix_on(live, t7);
			let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 128);
			let t28 = ix_on(live, t7);
			let t29 = ld_u64(x1b.wrapping_add(40u64 as usize) as *const u8, t28, 128);
			let t30 = i56a767b4ec2b84cf(l, lid0, live, a1, a0, 0u32, t27, 1u32, t29);
			let t31 = words2(live);
			for j in 0..8 { if t31[j] != 0 { core::ptr::copy(((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x8 = i57f635dfcafdb72d(l, lid0, live, x7.as_mut_ptr() as *const u8, 0u32);
			let mut t32 = live;
			loop {
				let t33 = splat(4294967295u32);
				let t34 = cne_r(x8, t33);
				t32 = t32 & t34;
				if !any(&t32) { break; }
				let mut t35 = Z2;
				let t36 = splat64(a1 as usize as u64);
				let t37 = splat(a0);
				let t38 = splat(2u32);
				let t39 = ib22974c45b223b2c(l, lid0, t32, t36, t37, x8, t38);
				let t40 = ne64(t39, x4);
				let t41 = t32 & t40;
				if any(&t41) {
					t35 = t35 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t35[r])));
				if any(&t42) {
					let t43 = splat(3u32);
					x9 = ib22974c45b223b2c(l, lid0, t42, t36, t37, x8, t43);
					let t44 = splat(4u32);
					x10 = ib22974c45b223b2c(l, lid0, t42, t36, t37, x8, t44);
					x11 = eq64(x9, x5);
					let t45 = eq64(x9, x6);
					let mut t46 = Z2;
					let t47 = t42 & t45;
					let t48 = t42 & !t45;
					if any(&t47) {
						let t49 = ia0daabd5d1522c3f(l, lid0, t47, x0, x1b, x1i, x10, x3);
						let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r])));
						t46 = bsl_r(t47, t50, t46);
					}
					if any(&t48) {
						let t51 = id2f1ba9b13827117(l, lid0, t48, x0, x1b, x1i, x2, x3, 1i32 != 0, x11, x10);
						let t52: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t51[r])));
						t46 = bsl_r(t48, t52, t46);
					}
					x12 = tst_r(t46, t46);
					let t53 = id2f1ba9b13827117(l, lid0, t42, x0, x1b, x1i, x2, x3, 0i32 != 0, x11, x10);
					let t54 = eq64(x9, x6);
					let t55 = t54 & x12;
					x13 = t53 | t55;
					let t56 = !x12;
					let t57 = t56 & x13;
					let t58 = t42 & t57;
					{
						let t59 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t58, t59, res);
						live = live & !t58;
					}
				}
				let t60 = t32 & live;
				let t61 = i57f635dfcafdb72d(l, lid0, t60, x7.as_mut_ptr() as *const u8, 0u32);
				x8 = bsl_r(t60, t61, x8);
				t32 = t32 & live;
			}
			if any(&live) {
				let t62 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t62, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn i7911d7aefcb2bea4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i2d0516deba327b22(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22 = t20 + t21;
		let t23 = clt_r(t0, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = i2336352a7e65214f(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
					i135d85f188c0fbce(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				iac375033e070ba8c(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36 = t32 + t35;
		let t37 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38 = t36 * t37;
		let t39 = clt_r(t0, t38);
		let t40 = live & t39;
		if any(&t40) {
			let t41 = i4367f4c19bc20b8b(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<2>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = words4(t43);
				let t51 = words2(t45);
				let t52 = words2(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ice860f928a9372d0(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = regs2(t53);
			} else {
				t48 = ic7aab19cdb1ec431(l, lid0, t40, t43, 32u32, t45, t47);
			}
			i7f9190b12deeb220(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn i79663a4cc72b7b73(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i010b43058168de95(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `probe_of_key`.
pub(super) unsafe fn i7996ad7e2c104741(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 208]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = i0a6950b44ca07f8c(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn i79baddb6d2432c0e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(480u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i475c2383d8ba51d9(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35 = t28 & t34;
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t28 & live;
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t39 = t7 & live;
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t39, t40, res);
			live = live & !t39;
		}
	}
	if any(&live) {
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(x0);
			let t44 = words2(x3);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, x2, t44[j]);
				let t48: u64 = t47 as usize as u64;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = iff24b5ab0e9fa887(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t49 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t50 = live;
		loop {
			let t51 = splat(x13);
			let t52 = clt_r(t51, x6);
			t50 = t50 & t52;
			if !any(&t50) { break; }
			let t53: R<4>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = words4(x12);
				let t56 = words2(x7);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], x13);
					let t60: u64 = t59 as u64;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = regs4(t57);
			} else {
				let t61 = splat(x13);
				t53 = i1c5ec8f209decd30(l, lid0, t50, x12, x7, t61);
			}
			let t62 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t63 = ne64(t53, (*x5)[t62]);
			let t64 = t50 & t63;
			{
				let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t64, t65, res);
				live = live & !t64;
			}
			let t66 = t50 & live;
			let t67 = x13;
			x13 = x13.wrapping_add(1u32);
			t50 = t50 & live;
		}
		if any(&live) {
			let t68 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t68, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i79c4d326e56a9027(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 208);
		let t11 = ie90e66d41d6f32eb(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `fx_removing`.
pub(super) unsafe fn i7a0335b93e6afd38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 2u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = a2 != 0u32;
	}
	res = t1;
	return res;
}

/// `ic_words`.
pub(super) unsafe fn i7a07396f215cbf07(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1 = x0 * cat_w(t0, Z2);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i7a129ee4ae12ad9c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 208);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 208);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 208);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 208);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 208);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 208);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 208);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 208);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 208);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 208);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 208);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_next`.
pub(super) unsafe fn i7a45d6160835bfb9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (2u32)) {
		res = ibde5ee060acccb09(l, lid0, live, x0, x2, x3);
		return res;
	}
	if ((x1) == (3u32)) {
		let t0 = i3564456b4c7d24f6(l, lid0, live, x0);
		let t1: u32;
		if (((x3).wrapping_add(1u32)) < (t0)) {
			t1 = x3.wrapping_add(1u32);
		} else {
			t1 = 4294967295u32;
		}
		res = splat(t1);
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
pub(super) unsafe fn i7a6ea09ec350b933(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `change_rows_change_inner`.
pub(super) unsafe fn i7a7e69bd3f8b9680(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i0e3bd44bfd5e5339(l, lid0, arg0, arg2, 0i32 != 0, t15, t16, 0u64 as u64 as usize as *const u8, x9, x10, arg8, arg8_x7);
}

/// `text_char`.
pub(super) unsafe fn i7a843731b7f7d17b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i7a9221cf9658fe0a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = iba19b19f5dfeb818(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = i3027e8f38d470552(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `wn_empty_heap`.
#[inline(never)]
pub(super) unsafe fn i7aac297684e2c5be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>) {
	let mut x7: u64 = 0;
	let mut x8 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i73a7a1d54d197ea5(l, lid0, live, x0, x3, x4);
	let t1 = splat(8u32);
	let t2 = x3 + t1;
	let t3 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3));
	let t5 = t2 + t4;
	let t6 = splat(20u32);
	let t7 = t5 + t6;
	let t8 = ix_on(live, t7);
	x8 = ld_u32(x0 as *const u8, t8, 1);
	let mut t9 = live;
	loop {
		let t10 = Z2;
		let t11 = cgt_r(x8, t10);
		t9 = t9 & t11;
		if !any(&t9) { break; }
		let t12 = iota(0u32);
		let t13 = ix_on(t9, t12);
		let t14 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t13, 8);
		let t15 = t14 + t10;
		let t16 = ix_on(t9, t15);
		let t17 = ld_u64(x0 as *const u8, t16, 1);
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x2);
			let t21 = words2(x5);
			let t22 = words2(x6);
			let t23 = words4(t17);
			let mut t24 = [0u32; 8];
			let mut t25 = t19;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0e4acd4eb67f5bae(l, lid0, x0, x1, t20[j], t21[j], t22[j], ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t18 = regs2(t24);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t18 = i2b96268a25a3f049(l, lid0, t9, t27, x1, x2, x5, x6, t17);
		}
		if6d6d581bbf1a8ec(l, lid0, t9, x0, t18);
		let t28: R<2>;
		let t29 = bits(&t9);
		if t29.count_ones() <= 2 {
			let t30 = words2(x8);
			let mut t31 = [0u32; 8];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
				let t34 = i37794388f244ad49(l, lid0, splat(u32::MAX), x0, t33, t30[j]);
				t31[j] = t34;
			}
			t28 = regs2(t31);
		} else {
			t28 = i75f2702f3a48ee43(l, lid0, t9, x0, t0.as_ptr() as *const u8, 0u32, x8);
		}
		x8 = t28;
	}
	let t35 = x3 + t1;
	let t36 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t37 = splat(8u32.wrapping_mul(t36));
	let t38 = t35 + t37;
	let t39 = t38 + t6;
	let t40 = Z2;
	let t41 = words2(t39);
	stj_u32(live, t40, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
}

/// `kill_less`.
pub(super) unsafe fn i7abf894af2b501d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `phase_encsum`.
pub(super) unsafe fn i7ade6c3257ee762b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 192);
	let mut t8x = [0u32; 8];
	let mut t8y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t8x.as_mut_ptr().add(4 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(4 * r), t7[r]); }
	for j in 0..8 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0)), vld1q_u32(t8x.as_ptr().add(4))]);
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<2> = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 192);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 192);
	let t16 = ic67af2eb699899f5(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, x4);
	let t17 = cge_r(x2, t16);
	let t18 = live & t17;
	{
		live = live & !t18;
	}
	if any(&live) {
		let t19 = if0f246f94cd13376(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x2, x3);
		let t20 = i7ec964a92e5c1526(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		i63659be3adb12fd4(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i7af82ce024da0ea3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia684d7ad60807054(l, lid0, live, x0, x1, x2);
	let t1 = i65a42414a609f36e(l, lid0, live, x0, t0);
	res = id32b86ce211559fa(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `consolidate_stats_items_n`.
pub(super) unsafe fn i7b6e1a332386df90(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i6bcabdf1de04efc4(l, lid0, live, t0.as_ptr(), x8);
		t4 = i3985493897ff55d0(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wv_mode`.
pub(super) unsafe fn i7bb0b5066732f960(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<4>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 5];
	let [mut x4, mut x10, mut x11] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	x5 = i64766a7a4af7cd88(l, lid0, live, x4, x3);
	x6 = i8948885df89372e9(l, lid0, live, x1);
	let t3 = Z2;
	x7 = ia1359a0fdae0f49b(l, lid0, live, x3, t3);
	let t4 = i6fc59f1b4ef46230(l, lid0, live, x4, x7);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = i0325dcefb930030e(l, lid0, t5, x0b, x0i, x1, x2, x7);
		let t8 = ne64(t7, x2);
		t6 = bsl_r(t5, t8, t6);
	}
	let t9 = live & t6;
	{
		let t10 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11 = splat(6u32);
		let t12 = ceq_r(x5, t11);
		let t13 = live & t12;
		{
			let t14 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(t13, t14, res);
			live = live & !t13;
		}
		if any(&live) {
			let t15 = splat(2u32);
			let t16 = ceq_r(x5, t15);
			let mut t17 = Z2;
			let t18 = live & t16;
			let t19 = live & !t16;
			{
				let t20 = splat(3u32);
				t17 = bsl_r(t18, t20, t17);
			}
			{
				let t21 = splat(3u32);
				let t22 = ceq_r(x5, t21);
				let mut t23 = Z2;
				let t24 = t19 & t22;
				let t25 = t19 & !t22;
				{
					t23 = bsl_r(t24, t15, t23);
				}
				{
					let t26 = splat(1u32);
					t23 = bsl_r(t25, t26, t23);
				}
				t17 = bsl_r(t19, t23, t17);
			}
			let t27: R<2>;
			let t28 = bits(&live);
			if t28.count_ones() <= 2 {
				let t29 = words2(x3);
				let t30 = words2(t17);
				let mut t31 = [0u32; 8];
				let mut t32 = t28;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i810d499c41928af9(l, lid0, splat(u32::MAX), t29[j], t30[j]);
					t31[j] = t33;
				}
				t27 = regs2(t31);
			} else {
				t27 = ia1359a0fdae0f49b(l, lid0, live, x3, t17);
			}
			x8 = t27;
			let t34: R<2>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = words2(x3);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], 1u32);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = splat(1u32);
				t34 = ia1359a0fdae0f49b(l, lid0, live, x3, t40);
			}
			x9 = t34;
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words4(x4);
				let t44 = words2(x8);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t41 = regs2(t45);
			} else {
				t41 = i6fc59f1b4ef46230(l, lid0, live, x4, x8);
			}
			let t48 = live & t41;
			if any(&t48) {
				x10 = i0325dcefb930030e(l, lid0, t48, x0b, x0i, x1, x2, x8);
				let t49 = lt64s(x10, splat64(0i64 as u64));
				let t50: R<2> = lo(x6);
				let t51 = ge64s(x10, cat_w(t50, Z2));
				let t52 = t49 | t51;
				let t53 = t48 & t52;
				{
					let t54 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t53, t54, res);
					live = live & !t53;
				}
				let t55 = t48 & live;
				if any(&t55) {
					let t56 = splat64(1u64.wrapping_shl(32u64 as u32)) | x10;
					res = bsl_w(t55, t56, res);
					live = live & !t55;
				}
			}
			if any(&live) {
				let t57 = ceq_r(x5, t15);
				let t58 = splat(3u32);
				let t59 = ceq_r(x5, t58);
				let t60 = t57 | t59;
				let t61 = live & t60;
				let mut t62: R<2> = t60;
				if any(&t61) {
					let t63: R<2>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = words4(x4);
						let t66 = words2(x9);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
							t67[j] = if t69 { u32::MAX } else { 0 };
						}
						t63 = regs2(t67);
					} else {
						t63 = i6fc59f1b4ef46230(l, lid0, t61, x4, x9);
					}
					t62 = bsl_r(t61, t63, t62);
				}
				let t70 = live & t62;
				if any(&t70) {
					x11 = i0325dcefb930030e(l, lid0, t70, x0b, x0i, x1, x2, x9);
					let t71 = lt64s(x11, splat64(0i64 as u64));
					let t72: R<2> = lo(x6);
					let t73 = ge64s(x11, cat_w(t72, Z2));
					let t74 = t71 | t73;
					let t75 = t70 & t74;
					{
						let t76 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t70 & live;
					if any(&t77) {
						let t78 = splat64(2u64.wrapping_shl(32u64 as u32)) | x11;
						res = bsl_w(t77, t78, res);
						live = live & !t77;
					}
				}
				if any(&live) {
					let t79 = ceq_r(x6, t3);
					let mut t80 = Z2;
					let t81 = live & t79;
					let t82 = live & !t79;
					{
						t80 = bsl_r(t81, t3, t80);
					}
					{
						t80 = bsl_r(t82, t58, t80);
					}
					let t83: R<2> = lo(t80);
					let t84 = shl64(cat_w(t83, Z2), 32u64 as u32);
					res = bsl_w(live, t84, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `ix_place_pass`.
pub(super) unsafe fn i7bc03571971f6f14(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x3 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = ie456531a7032b847(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9 = t0 * t8;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t5);
}

/// `wn_alloc`.
pub(super) unsafe fn i7c05d21403e3b800(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat64(x0.wrapping_add(384usize).wrapping_add(44usize) as usize as u64);
	x2 = i1e5b5188ef48fa5e(l, lid0, live, t2, t1);
	let t3 = t0 * x1;
	let t4 = splat64(x0.wrapping_add(384usize).wrapping_add(48usize) as usize as u64);
	let t5 = i1e5b5188ef48fa5e(l, lid0, live, t4, t3);
	res = x2;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i7c18cd262a36a9ac(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: &mut [R<2>; 4]) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<2> = lo((*x2)[t0]);
		let t2 = shl64(cat_w(t1, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7 = x0 ^ t5;
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = lo(t11);
	return res;
}

/// `wv_cout`.
#[inline]
pub(super) unsafe fn i7c1f975cbe39cc75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ibd6f85d1b4f7551f(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = iac98e9ce7091c25a(l, lid0, live, t1, t0, 4u32);
	res = R(core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(7u32))));
	return res;
}

