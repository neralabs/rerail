//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_pv_term`.
#[inline(never)]
pub(super) unsafe fn ib35a5ba4e2dee07b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut R<4>) -> R<2> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	let t1 = splat(4294967294u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = iota(x2i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t5, 128);
		let t7: R<4>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = words4(x1);
			let t10 = words2(t6);
			let t11 = words2(x4);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i98363c20b1f87b0f(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = ifba3bb829c85bc00(l, lid0, t3, x1, t6, x4);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(t3, t7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t16 = splat(1u32);
		res = bsl_r(t3, t16, res);
		live = live & !t3;
	}
	if any(&live) {
		x6 = ib7524483d4d3c9fb(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x6, t17);
		let t19 = live & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = words4(x1);
				let t24 = words2(x6);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 12u32);
					t25[j] = t27;
				}
				t21 = regs2(t25);
			} else {
				t21 = i1d6107b802806e0e(l, lid0, t19, x1, x6, 12u32);
			}
			let t28 = clt_r(x4, t21);
			t20 = bsl_r(t19, t28, t20);
		}
		let t29 = live & t20;
		if any(&t29) {
			let t30: R<4>;
			let t31 = bits(&t29);
			if t31.count_ones() <= 2 {
				let t32 = words4(x1);
				let t33 = words2(x6);
				let t34 = words2(x4);
				let mut t35 = [0u32; 16];
				let mut t36 = t31;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j]);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t30 = regs4(t35);
			} else {
				t30 = i7210498683b14960(l, lid0, t29, x1, x6, x4);
			}
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(t29, t30, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
			let t39 = splat(1u32);
			res = bsl_r(t29, t39, res);
			live = live & !t29;
		}
		if any(&live) {
			let t40 = cne_r(x6, t17);
			let t41 = live & t40;
			if any(&t41) {
				let t42 = iota(x2i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u64(x2b as *const u8, t43, 128);
				let t45 = ix_on(t41, t42);
				let t46 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t45, 128);
				let t47: R<4>;
				let t48 = bits(&t41);
				if t48.count_ones() <= 2 {
					let t49 = words4(x1);
					let t50 = words2(x6);
					let mut t51 = [0u32; 16];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t47 = regs4(t51);
				} else {
					t47 = i1e933406717761bf(l, lid0, t41, x1, x6);
				}
				let t55 = splat64(((-1i32) as i64) as u64);
				let t56 = splat64(((-1i32) as i64) as u64);
				x7 = ie1c1eedb49888e82(l, lid0, t41, x0, t44, t46, t47, t55, t56);
				let t57 = ceq_r(x7, t17);
				let mut t58 = Z2;
				let t59 = t41 & t57;
				let t60 = t41 & !t57;
				{
					let t61 = Z2;
					t58 = bsl_r(t59, t61, t58);
				}
				if any(&t60) {
					let t62 = ix_on(t60, t42);
					let t63 = ld_u64(x2b as *const u8, t62, 128);
					let t64 = cat_w(lo(x7), Z2);
					let t65 = ic09a6fd44be45b2f(l, lid0, t60, x0, t63, t64, &mut (*x5));
					t58 = bsl_r(t60, t65, t58);
				}
				res = bsl_r(t41, t58, res);
				live = live & !t41;
			}
			if any(&live) {
				let t66 = iota(x2i);
				let t67 = ix_on(live, t66);
				let t68 = ld_u64(x2b as *const u8, t67, 128);
				let t69 = ix_on(live, t66);
				let t70 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t69, 128);
				let t71 = ic98e7ffd3d19992c(l, lid0, live, x0, x1, t68, t70, x3, x4, &mut (*x5));
				res = bsl_r(live, t71, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `enc_open`.
pub(super) unsafe fn ib360c80d6a32a7e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12, mut x15, mut x16, mut x17] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0: u32;
	if ((x4) > (1u32)) {
		t0 = x4;
	} else {
		t0 = 1u32;
	}
	x5 = t0;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (2u32)) {
		x6 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
		let t1: u32;
		if ((x6) > (1u32)) {
			t1 = x6;
		} else {
			t1 = 1u32;
		}
		x7 = t1;
		x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
		let t2 = splat(4294967295u32);
		let t3 = ceq_r(x8, t2);
		let t4 = ceq_r(x9, t2);
		let t5 = t3 | t4;
		let t6 = live & t5;
		{
			res = bsl_r(t6, t2, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = bits(&live);
			if t7.count_ones() <= 2 {
				let t8 = words2(x8);
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t8[j], 16u32);
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x8, 16u32);
			}
			let t10 = bits(&live);
			if t10.count_ones() <= 2 {
				let t11 = words2(x9);
				let mut t12 = t10;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t11[j], 24u32.wrapping_mul(x5));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x9, 24u32.wrapping_mul(x5));
			}
			let t13 = Z2;
			let t14 = x8 + t13;
			let t15 = splat(x4);
			let t16 = words2(t14);
			stj_u32(live, t15, |j| (x1 as *mut u8).add(t16[j] as usize * 1));
			let t17 = splat(4u32);
			let t18 = x8 + t17;
			let t19 = splat(x2);
			let t20 = words2(t18);
			stj_u32(live, t19, |j| (x1 as *mut u8).add(t20[j] as usize * 1));
			x10 = 0u32;
			let mut t21 = live;
			loop {
				let t22 = splat(if x10 < x4 { u32::MAX } else { 0 });
				t21 = t21 & t22;
				if !any(&t21) { break; }
				let t23 = splat(x10.wrapping_mul(24u32));
				x11 = x9 + t23;
				x12 = i8eac44cf4742a1ab(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
				let t24 = ceq_r(x12, t2);
				let t25 = t21 & t24;
				{
					res = bsl_r(t25, t2, res);
					live = live & !t25;
				}
				let t26 = t21 & live;
				if any(&t26) {
					let t27 = bits(&t26);
					if t27.count_ones() <= 2 {
						let t28 = words2(x12);
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t28[j], 64u32.wrapping_mul(x7));
						}
					} else {
						i04835d204196c61c(l, lid0, t26, x1, x12, 64u32.wrapping_mul(x7));
					}
					let t30 = x11 + t13;
					let t31 = splat(x2);
					let t32 = words2(t30);
					stj_u32(t26, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
					let t33 = splat(8u32);
					let t34 = x11 + t33;
					let t35 = splat(1u32);
					let t36 = words2(t34);
					stj_u32(t26, t35, |j| (x1 as *mut u8).add(t36[j] as usize * 1));
					let t37 = splat(16u32);
					let t38 = x11 + t37;
					let t39 = bits(&t26);
					if t39.count_ones() <= 2 {
						let t40 = words2(t38);
						let t41 = words2(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						i56bee6919b727b41(l, lid0, t26, x1, t38, x12, t43, 8u32);
					}
				}
				let t44 = t21 & live;
				let t45 = x10;
				x10 = x10.wrapping_add(1u32);
				t21 = t21 & live;
			}
			if any(&live) {
				let t46 = splat(8u32);
				let t47 = x8 + t46;
				let t48 = bits(&live);
				if t48.count_ones() <= 2 {
					let t49 = words2(t47);
					let t50 = words2(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					i56bee6919b727b41(l, lid0, live, x1, t47, x9, t52, 4u32);
				}
				res = bsl_r(live, x8, res);
				live = live & !live;
			}
		}
	}
	if any(&live) {
		let t53 = i506ec0c0a150216d(l, lid0, live, x0);
		x13 = (t53.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
		let t54: u32;
		if ((x13) > (1u32)) {
			t54 = x13;
		} else {
			t54 = 1u32;
		}
		x14 = t54;
		x15 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x15, t55);
		let t57 = ceq_r(x16, t55);
		let t58 = t56 | t57;
		let t59 = ceq_r(x17, t55);
		let t60 = t58 | t59;
		let t61 = live & t60;
		{
			res = bsl_r(t61, t55, res);
			live = live & !t61;
		}
		if any(&live) {
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = words2(x15);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t63[j], 112u32);
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x15, 112u32);
			}
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = words2(x16);
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t66[j], 136u32.wrapping_mul(x5));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x16, 136u32.wrapping_mul(x5));
			}
			let t68 = bits(&live);
			if t68.count_ones() <= 2 {
				let t69 = words2(x17);
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					i1b62d6e41644d4df(l, lid0, splat(u32::MAX), x1, t69[j], 200u32.wrapping_mul(x14));
				}
			} else {
				i04835d204196c61c(l, lid0, live, x1, x17, 200u32.wrapping_mul(x14));
			}
			let t71: u32;
			if ((x4) < (8u32)) {
				t71 = x4;
			} else {
				t71 = 8u32;
			}
			x18 = t71;
			let t72 = Z2;
			let t73 = x15 + t72;
			let t74 = splat(x4);
			let t75 = words2(t73);
			stj_u32(live, t74, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
			let t76 = splat(4u32);
			let t77 = x15 + t76;
			let t78 = splat(x2);
			let t79 = words2(t77);
			stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
			let t80 = splat(8u32);
			let t81 = x15 + t80;
			let t82 = splat(x18);
			let t83 = words2(t81);
			stj_u32(live, t82, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			x19 = 0u32;
			loop {
				if !(x19 < x18) { break; }
				let t84 = splat(((a0.wrapping_add((48u32.wrapping_add(x19) as u64) as usize) as *const u8).read_unaligned() as u16) as u32);
				let t85 = words2(x15);
				stj_u16(live, t84, |j| (x1.wrapping_add(16u64 as usize).wrapping_add((2u32.wrapping_mul(x19) as u64) as usize) as *mut u8).add(t85[j] as usize * 1));
				let t86 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			x20 = 0u32;
			loop {
				if !(x20 < x13) { break; }
				let t87: R<2>;
				let t88 = bits(&live);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 8];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = ife423366230c8253(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = regs2(t89);
				} else {
					let t92 = ife423366230c8253(l, lid0, live, a0, x20);
					t87 = splat(t92);
				}
				let t93 = splat(x20.wrapping_mul(200u32));
				let t94 = x17 + t93;
				let t95 = t94 + t72;
				let t96 = words2(t95);
				stj_u32(live, t87, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
				let t97 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t98 = splat(12u32);
			let t99 = x15 + t98;
			let t100 = splat(x13);
			let t101 = words2(t99);
			stj_u32(live, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = splat(32u32);
			let t103 = x15 + t102;
			let t104 = bits(&live);
			if t104.count_ones() <= 2 {
				let t105 = words2(t103);
				let t106 = words2(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				i56bee6919b727b41(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110 = x15 + t109;
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = words2(t110);
				let t113 = words2(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				i56bee6919b727b41(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = bsl_r(live, x15, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_single`.
pub(super) unsafe fn ib360deddde8ce5f7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = i7dbdae0436ccd8e1(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x10, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		x7 = i13051206617fb895(l, lid0, t1, x0, x10);
		x8 = i01879d3765351561(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ib22974c45b223b2c(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(x1 as usize as u64);
			t9 = i8b09ae887d7f6382(l, lid0, t1, t15, t8);
		}
		let t16 = t1 & !t9;
		let mut t17: R<2> = t9;
		if any(&t16) {
			let t18 = ib22974c45b223b2c(l, lid0, t16, t5, t6, x10, t7);
			let t19: R<4>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t19 = regs4(t21);
			} else {
				let t25 = i2d811dd0d40d6ed8(l, lid0, t16, x1, 28u32);
				t19 = splat64(t25 as u64);
			}
			let t26 = eq64(t18, t19);
			t17 = bsl_r(t16, t26, t17);
		}
		let t27 = t1 & t17;
		if any(&t27) {
			t4 = t4 | t27;
		}
		let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t28) {
			let t29 = splat(5u32);
			let t30 = ib22974c45b223b2c(l, lid0, t28, t5, t6, x10, t29);
			let t31 = icfb3d2082cf714c9(l, lid0, t28, x0, x2, x3, x7, x8);
			let t32: R<2>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = words4(t30);
				let t35 = words2(t31);
				let mut t36 = [0u32; 8];
				let mut t37 = t33;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t34[8 + j] as u64) << 32 | t34[j] as u64) as i64, t35[j]);
					t36[j] = t38;
				}
				t32 = regs2(t36);
			} else {
				let t39 = splat64(x1 as usize as u64);
				t32 = iec951196566f6949(l, lid0, t28, t39, t30, t31);
			}
			let t40 = ceq_r(t32, t2);
			let t41 = t28 & t40;
			{
				let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t41, t42, res);
				live = live & !t41;
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t4[r])));
			if any(&t43) {
				x11 = ie1c1eedb49888e82(l, lid0, t43, x0, x2, x3, x7, x8, t0);
				let t44 = ceq_r(x11, t2);
				let t45 = t43 & t44;
				{
					let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t45, t46, res);
					live = live & !t45;
				}
				let t47: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t4[r])));
				if any(&t47) {
					let t48 = cat_w(lo(x11), Z2);
					let t49 = ic09a6fd44be45b2f(l, lid0, t47, x0, x2, t48, &mut x12);
					let t50 = splat(1u32);
					let t51 = cne_r(t49, t50);
					let t52 = t47 & t51;
					{
						let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t52, t53, res);
						live = live & !t52;
					}
					let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t4[r])));
					if any(&t54) {
						let t55 = ne64(x9, x12);
						let t56 = x6 & t55;
						let t57 = t54 & t56;
						{
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t57, t58, res);
							live = live & !t57;
						}
						let t59: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t4[r])));
						if any(&t59) {
							let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t59, t60, x4);
							let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t59, t61, x6);
							x9 = bsl_w(t59, x12, x9);
						}
					}
				}
			}
		}
		let t62 = t1 & live;
		let t63 = i7dbdae0436ccd8e1(l, lid0, t62, x0, x2, x3, x5, x7, x8);
		x10 = bsl_r(t62, t63, x10);
		t1 = t1 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `px_hash_row`.
pub(super) unsafe fn ib3a03386339d061d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x5);
			x4 = if3e6ac3194b83575(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn ib3a2423e48301918(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	res = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	return res;
}

/// `change_rows_header_items_inner`.
pub(super) unsafe fn ib3a951c98c9a5ba7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2466e90fdbd8e40f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2466e90fdbd8e40f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_alive`.
pub(super) unsafe fn ib3c55599156bb434(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = x1 - t0;
	let t1 = splat64(a2 as usize as u64);
	let t2 = ic2cfa652d24348c0(l, lid0, live, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = words2(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = regs2(t8);
		} else {
			t5 = i3cb15ad2945a3dbc(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t5[r]), vreinterpretq_s32_u32(t11[r]))));
		t4 = bsl_r(t3, t12, t4);
	}
	res = t4;
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ib3dd82f6f068e20d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `delta_sort_items`.
pub(super) unsafe fn ib3fd310d2b406559(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(t1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x2, t3);
	}
	{
		let t6 = Z2;
		t3 = bsl_r(t5, t6, t3);
	}
	res = t3;
	return res;
}

/// `sha_rotr`.
#[inline]
pub(super) unsafe fn ib41799186c05285a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))));
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))));
	res = t0 | t1;
	return res;
}

/// `wave_source_count_inner`.
pub(super) unsafe fn ib41e6c32fe582b29(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ibd4f8481fb585b67(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibd9704073a446717(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i202d78b8867c87df(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 1u32);
			let t23 = splat(268435456u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ib442099aa52bd358(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i2b0b5a475ca1e1d8(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `wv_known`.
pub(super) unsafe fn ib45829c242896b34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 2u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x2 == 5u32;
	}
	res = t1;
	return res;
}

/// `enc_sizes`.
pub(super) unsafe fn ib4940f469f105292(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = i1c37e5db077bc1a4(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i15aca34bda10e412(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i5dff316fc1db7073(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i5dff316fc1db7073(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i5dff316fc1db7073(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i5dff316fc1db7073(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i5dff316fc1db7073(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `ch_pv_joins`.
pub(super) unsafe fn ib529c0c554a33167(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = ibf5c35ea65c5f29a(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t2 = splat64(x1 as usize as u64);
	x4 = if5b8ea083169c527(l, lid0, live, x0, t2, x2b, x2i, t1);
	let t3 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
	let t4 = ne64(x4, splat64(t3 as u64));
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t7 = regs4(t9);
		} else {
			let t13 = i2d811dd0d40d6ed8(l, lid0, t5, x1, 25u32);
			t7 = splat64(t13 as u64);
		}
		let t14 = ne64(x4, t7);
		t6 = bsl_r(t5, t14, t6);
	}
	let t15 = live & t6;
	let mut t16: R<2> = t6;
	if any(&t15) {
		let t17: R<4>;
		let t18 = bits(&t15);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, t15, x1, 27u32);
			t17 = splat64(t23 as u64);
		}
		let t24 = ne64(x4, t17);
		t16 = bsl_r(t15, t24, t16);
	}
	res = t16;
	return res;
}

/// `wv_xprobe`.
pub(super) unsafe fn ib52ce8dd7e832c0b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 208]; 8] {
	let mut x11 = [[0u8; 208]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<2>;
		let t7 = bits(&t2);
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
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 120);
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			let t28 = splat(x9);
			t21 = i193d88961943e24a(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let t31 = t2 & !t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33: R<2>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = regs2(t36);
			} else {
				let t39 = splat(x9);
				t33 = ia853b0d90eb497fd(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40 = !t33;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = t2 & t32;
		if any(&t41) {
			t18 = t18 | t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t42) {
			let t43 = ceq_r(x4, t0);
			let t44 = t42 & t43;
			if any(&t44) {
				x5 = bsl_r(t44, x10, x5);
				let t45 = splat(x9);
				let t46 = id3419d8a2dee6abb(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = bsl_w(t44, t46, x7);
			}
			let t47 = t42 & !t43;
			if any(&t47) {
				x6 = bsl_r(t47, x10, x6);
				let t48 = splat(x9);
				let t49 = id3419d8a2dee6abb(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = bsl_w(t47, t49, x8);
			}
			let t50 = x4;
			x4 = x4 - t42;
		}
		let t51 = t2 & live;
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 120);
	let t56 = i4adc73ec7020fc0b(l, lid0, live, t55, x3);
	let t57 = words2(live);
	for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words2(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<2> = lo(x6);
	let t61 = shl64(cat_w(t60, Z2), 4u64 as u32);
	let t62: R<2> = lo(x5);
	let t63 = cat_w(t62, Z2) | t61;
	let t64 = words2(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words2(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words2(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `enc_field_bits`.
pub(super) unsafe fn ib55ed740cc84e7d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x3[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x3[r])));
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<2> = lo(x1);
	let t5 = x0 + cat_w(t4, Z2);
	let t6 = ge64(x4, t5);
	let t7 = t3 | t6;
	let t8 = live & t7;
	{
		let t9 = splat64(0u64);
		res = bsl_w(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = x0 - x4;
			let t15: R<2> = lo(t14);
			let t16: R<2> = lo(t15);
			let t17 = shlv64(x2, t16);
			t11 = bsl_w(t12, t17, t11);
		}
		{
			let t18 = x4 - x0;
			let t19: R<2> = lo(t18);
			let t20: R<2> = lo(t19);
			let t21 = shrv64(x2, t20);
			t11 = bsl_w(t13, t21, t11);
		}
		res = bsl_w(live, t11, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn ib57f0828891081c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ie952ef4b7529861b(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `text_len`.
pub(super) unsafe fn ib58654d8057fb913(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn ib5987e32bcad2235(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia8da2ca4a706dc2d(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21 = !t20;
	let mut t22: R<2> = t20;
	if any(&t21) {
		let t23: R<2>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = regs2(t25);
		} else {
			let t28 = i736016fbe3cc6873(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = bsl_r(t21, t23, t22);
	}
	{
		live = live & !t22;
	}
	if any(&live) {
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i414dac7ff152dbf2(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			iac92274433ecaf80(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t33 = i7f6576c8cc8f6078(l, lid0, live, t31, t15.as_ptr(), t32);
		i17ae5b67f67d7b6e(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 3u32, arg5);
		let t34 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t34) {
			let t35 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			iedc95c3f66dd6381(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t36) {
			let t37 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			i68316b089353d6af(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `probe_of_key`.
pub(super) unsafe fn ib5b139fb4f22a02d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 208]; 8] {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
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
				let t3 = words2(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = words4(x5);
				let mut x5_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words4(x5);
				t6[j] = x5_j as u32;
				t6[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8 = clt_r(t7, x4);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = bsl_w(t0, t9, x5);
		let t10 = t0 & live;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = i6ee0a3cce9d92274(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..8 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `k0_lit`.
pub(super) unsafe fn ib5b9a0cb4b629e5a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x8 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x8, live);
	x9 = icd83627117990083(l, lid0, live, x8, x5);
	let t6 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t7 = splat(25u32);
	let t8 = ceq_r(x9, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10 = ix_on(t9, t0);
		let t11 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t10, 288);
		let t12 = i717269a01fee105b(l, lid0, t9, x0b, x0i, x1b, x1i, x2, x3, x4, t11, x5, &mut (*x7));
		res = bsl_r(t9, t12, res);
		live = live & !t9;
	}
	if any(&live) {
		let t13 = splat(26u32);
		let t14 = ceq_r(x9, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = words4(x8);
				let t19 = words2(x5);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 33u32);
					t20[j] = vgetq_lane_u32::<0>(t22[0]);
				}
				t16 = regs2(t20);
			} else {
				t16 = i52a52a764aff6ca5(l, lid0, t15, x8, x5, 33u32);
			}
			x10 = t16;
			let t23 = ceq_r(x10, t6);
			let t24 = t15 & t23;
			if any(&t24) {
				let mut t25 = t24;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t25, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t26 = splat(9u32);
					res = bsl_r(t25, t26, res);
					live = live & !t25;
					t25 = t25 & live;
					if any(&t25) {
						let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t25 = t25 & t27;
					}
					if !any(&t25) { break; }
				}
			}
			let t28 = t15 & live;
			if any(&t28) {
				let t29: R<2>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = words4(x8);
					let t32 = words2(x10);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = vgetq_lane_u32::<0>(t35[0]);
					}
					t29 = regs2(t33);
				} else {
					t29 = icd83627117990083(l, lid0, t28, x8, x10);
				}
				let t36 = cne_r(t29, t7);
				let t37 = t28 & t36;
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t38, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t39 = splat(10u32);
						res = bsl_r(t38, t39, res);
						live = live & !t38;
						t38 = t38 & live;
						if any(&t38) {
							let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t38 = t38 & t40;
						}
						if !any(&t38) { break; }
					}
				}
				let t41 = t28 & live;
				if any(&t41) {
					let t42 = ix_on(t41, t0);
					let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 288);
					let t44 = i717269a01fee105b(l, lid0, t41, x0b, x0i, x1b, x1i, x2, x3, x4, t43, x10, &mut (*x7));
					res = bsl_r(t41, t44, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t45 = splat(27u32);
			let t46 = cne_r(x9, t45);
			let t47 = live & t46;
			if any(&t47) {
				let mut t48 = t47;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t48, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t49 = splat(13u32);
					res = bsl_r(t48, t49, res);
					live = live & !t48;
					t48 = t48 & live;
					if any(&t48) {
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t48 = t48 & t50;
					}
					if !any(&t48) { break; }
				}
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words4(x8);
					let t54 = words2(x5);
					let mut t55 = [0u32; 8];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], 35u32);
						t55[j] = vgetq_lane_u32::<0>(t57[0]);
					}
					t51 = regs2(t55);
				} else {
					t51 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 35u32);
				}
				x11 = t51;
				let t58 = ceq_r(x11, t6);
				let t59 = live & t58;
				if any(&t59) {
					let mut t60 = t59;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t60, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t61 = splat(11u32);
						res = bsl_r(t60, t61, res);
						live = live & !t60;
						t60 = t60 & live;
						if any(&t60) {
							let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t60 = t60 & t62;
						}
						if !any(&t60) { break; }
					}
				}
				if any(&live) {
					let t63: R<2>;
					let t64 = bits(&live);
					if t64.count_ones() <= 2 {
						let t65 = words4(x8);
						let t66 = words2(x5);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 34u32);
							t67[j] = vgetq_lane_u32::<0>(t69[0]);
						}
						t63 = regs2(t67);
					} else {
						t63 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 34u32);
					}
					x12 = t63;
					let t70: R<2>;
					let t71 = bits(&live);
					if t71.count_ones() <= 2 {
						let t72 = words4(x8);
						let t73 = words2(x5);
						let mut t74 = [0u32; 8];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 36u32);
							t74[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t70 = regs2(t74);
					} else {
						t70 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 36u32);
					}
					x13 = t70;
					let t77 = ceq_r(x13, t6);
					let mut t78 = Z2;
					let t79 = live & t77;
					let t80 = live & !t77;
					{
						let t81 = Z2;
						t78 = bsl_r(t79, t81, t78);
					}
					if any(&t80) {
						let t82: R<2>;
						let t83 = bits(&t80);
						if t83.count_ones() <= 2 {
							let t84 = words4(x8);
							let t85 = words2(x13);
							let mut t86 = [0u32; 8];
							let mut t87 = t83;
							while t87 != 0 {
								let j = t87.trailing_zeros() as usize;
								t87 &= t87 - 1;
								let t88 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j]);
								t86[j] = vgetq_lane_u32::<0>(t88[0]);
							}
							t82 = regs2(t86);
						} else {
							t82 = icd83627117990083(l, lid0, t80, x8, x13);
						}
						t78 = bsl_r(t80, t82, t78);
					}
					x14 = t78;
					let t89 = ceq_r(x12, t6);
					let mut t90 = Z2;
					let t91 = live & t89;
					let t92 = live & !t89;
					{
						let t93 = Z2;
						t90 = bsl_r(t91, t93, t90);
					}
					if any(&t92) {
						let t94: R<2>;
						let t95 = bits(&t92);
						if t95.count_ones() <= 2 {
							let t96 = words4(x8);
							let t97 = words2(x12);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = vgetq_lane_u32::<0>(t100[0]);
							}
							t94 = regs2(t98);
						} else {
							t94 = icd83627117990083(l, lid0, t92, x8, x12);
						}
						t90 = bsl_r(t92, t94, t90);
					}
					x15 = t90;
					let t101 = splat(35u32);
					let t102 = ceq_r(x14, t101);
					let t103 = ceq_r(x15, t101);
					let t104 = t102 | t103;
					let t105 = live & t104;
					if any(&t105) {
						let t106: R<4>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = words2(x11);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t108[j]);
								let t112: u64 = t111 as u64;
								t109[j] = t112 as u32;
								t109[8 + j] = (t112 >> 32) as u32;
							}
							t106 = regs4(t109);
						} else {
							let t113: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
							let t114: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
							let t115 = cat_w(lo(t113), lo(t114));
							let t116 = splat64(x0b as usize as u64) + t115;
							let t117 = cat_w(lo(t116), hi(t116));
							t106 = i1191676f798a88c6(l, lid0, t105, t117, x11);
						}
						let t118 = ix_on(t105, t0);
						let t119 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t118, 288);
						let t120 = ne64(t106, t119);
						let t121 = t105 & t120;
						if any(&t121) {
							let mut t122 = t121;
							loop {
								let t123 = ceq_r(x14, t101);
								let mut t124 = Z2;
								let t125 = t122 & t123;
								let t126 = t122 & !t123;
								{
									t124 = bsl_r(t125, x13, t124);
								}
								{
									t124 = bsl_r(t126, x12, t124);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t122, t124, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t127 = splat(20u32);
								res = bsl_r(t122, t127, res);
								live = live & !t122;
								t122 = t122 & live;
								if any(&t122) {
									let t128 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t122 = t122 & t128;
								}
								if !any(&t122) { break; }
							}
						}
						let t129 = t105 & live;
						if any(&t129) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t129, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t129, t6, res);
							live = live & !t129;
						}
					}
					if any(&live) {
						let t130 = splat(31u32);
						let t131 = ceq_r(x14, t130);
						let t132 = splat(32u32);
						let t133 = ceq_r(x14, t132);
						let t134 = t131 | t133;
						let t135 = live & t134;
						let mut t136: R<2> = t134;
						if any(&t135) {
							let t137: R<4>;
							let t138 = bits(&t135);
							if t138.count_ones() <= 2 {
								let t139 = words2(x11);
								let mut t140 = [0u32; 16];
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									let t142 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t139[j]);
									let t143: u64 = t142 as u64;
									t140[j] = t143 as u32;
									t140[8 + j] = (t143 >> 32) as u32;
								}
								t137 = regs4(t140);
							} else {
								let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
								let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
								let t146 = cat_w(lo(t144), lo(t145));
								let t147 = splat64(x0b as usize as u64) + t146;
								let t148 = cat_w(lo(t147), hi(t147));
								t137 = i1191676f798a88c6(l, lid0, t135, t148, x11);
							}
							let t149 = ix_on(t135, t0);
							let t150 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t149, 288);
							let t151 = eq64(t137, t150);
							t136 = bsl_r(t135, t151, t136);
						}
						let t152 = live & t136;
						if any(&t152) {
							let t153 = ceq_r(x12, t6);
							let t154 = t152 & t153;
							if any(&t154) {
								let mut t155 = t154;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t155, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t156 = splat(12u32);
									res = bsl_r(t155, t156, res);
									live = live & !t155;
									t155 = t155 & live;
									if any(&t155) {
										let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t155 = t155 & t157;
									}
									if !any(&t155) { break; }
								}
							}
							let t158 = t152 & live;
							if any(&t158) {
								let t159 = ceq_r(x14, t130);
								let t160 = t158 & t159;
								if any(&t160) {
									let t161: R<2>;
									let t162 = bits(&t160);
									if t162.count_ones() <= 2 {
										let t163 = words4(x8);
										let t164 = words2(x13);
										let mut t165 = [0u32; 8];
										let mut t166 = t162;
										while t166 != 0 {
											let j = t166.trailing_zeros() as usize;
											t166 &= t166 - 1;
											let t167 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j], 39u32);
											t165[j] = vgetq_lane_u32::<0>(t167[0]);
										}
										t161 = regs2(t165);
									} else {
										t161 = i52a52a764aff6ca5(l, lid0, t160, x8, x13, 39u32);
									}
									x16 = t161;
									let t168 = ceq_r(x16, t6);
									let t169 = t160 & t168;
									if any(&t169) {
										let mut t170 = t169;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t170, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t171 = splat(16u32);
											res = bsl_r(t170, t171, res);
											live = live & !t170;
											t170 = t170 & live;
											if any(&t170) {
												let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t170 = t170 & t172;
											}
											if !any(&t170) { break; }
										}
									}
									let t173 = t160 & live;
									if any(&t173) {
										let t174 = ix_on(t173, t0);
										let t175 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t174, 288);
										let t176 = sx64(x3);
										let t177 = sx64(x4);
										let t178 = ix_on(t173, t0);
										let t179 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t178, 288);
										let t180: R<4>;
										let t181 = bits(&t173);
										if t181.count_ones() <= 2 {
											let t182 = words2(x16);
											let mut t183 = [0u32; 16];
											let mut t184 = t181;
											while t184 != 0 {
												let j = t184.trailing_zeros() as usize;
												t184 &= t184 - 1;
												let t185 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t182[j]);
												let t186: u64 = t185 as u64;
												t183[j] = t186 as u32;
												t183[8 + j] = (t186 >> 32) as u32;
											}
											t180 = regs4(t183);
										} else {
											let t187: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
											let t188: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
											let t189 = cat_w(lo(t187), lo(t188));
											let t190 = splat64(x0b as usize as u64) + t189;
											let t191 = cat_w(lo(t190), hi(t190));
											t180 = i1191676f798a88c6(l, lid0, t173, t191, x16);
										}
										let t192 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t173, x1b, x1i, 1u32, t175, t192, t176, t177, t179, t180);
										let t193: R<2>;
										let t194 = bits(&t173);
										if t194.count_ones() <= 2 {
											let t195 = words4(x8);
											let t196 = words2(x13);
											let mut t197 = [0u32; 8];
											let mut t198 = t194;
											while t198 != 0 {
												let j = t198.trailing_zeros() as usize;
												t198 &= t198 - 1;
												let t199 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j], 30u32);
												t197[j] = vgetq_lane_u32::<0>(t199[0]);
											}
											t193 = regs2(t197);
										} else {
											t193 = i52a52a764aff6ca5(l, lid0, t173, x8, x13, 30u32);
										}
										x17 = t193;
										let t200 = cne_r(x17, t6);
										let t201 = t173 & t200;
										if any(&t201) {
											let mut t202 = t201;
											loop {
												x18 = idc628bba28151cda(l, lid0, t202, x0b, x0i, x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t203 = cne_r(x18, t6);
												let t204 = t202 & t203;
												{
													res = bsl_r(t204, x18, res);
													live = live & !t204;
												}
												t202 = t202 & live;
												if any(&t202) {
													let t205 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t202 = t202 & t205;
												}
												if !any(&t202) { break; }
											}
										}
									}
								}
								let t206 = t158 & !t159;
								if any(&t206) {
									let t207: R<2>;
									let t208 = bits(&t206);
									if t208.count_ones() <= 2 {
										let t209 = words4(x8);
										let t210 = words2(x13);
										let mut t211 = [0u32; 8];
										let mut t212 = t208;
										while t212 != 0 {
											let j = t212.trailing_zeros() as usize;
											t212 &= t212 - 1;
											let t213 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
											t211[j] = vgetq_lane_u32::<0>(t213[0]);
										}
										t207 = regs2(t211);
									} else {
										t207 = i52a52a764aff6ca5(l, lid0, t206, x8, x13, 35u32);
									}
									x19 = t207;
									let t214 = ceq_r(x19, t6);
									let t215 = t206 & t214;
									if any(&t215) {
										let mut t216 = t215;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t216, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t217 = splat(17u32);
											res = bsl_r(t216, t217, res);
											live = live & !t216;
											t216 = t216 & live;
											if any(&t216) {
												let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t216 = t216 & t218;
											}
											if !any(&t216) { break; }
										}
									}
									let t219 = t206 & live;
									if any(&t219) {
										let t220 = ix_on(t219, t0);
										let t221 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t220, 288);
										let t222 = sx64(x3);
										let t223 = sx64(x4);
										let t224 = ix_on(t219, t0);
										let t225 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t224, 288);
										let t226: R<4>;
										let t227 = bits(&t219);
										if t227.count_ones() <= 2 {
											let t228 = words2(x19);
											let mut t229 = [0u32; 16];
											let mut t230 = t227;
											while t230 != 0 {
												let j = t230.trailing_zeros() as usize;
												t230 &= t230 - 1;
												let t231 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t228[j]);
												let t232: u64 = t231 as u64;
												t229[j] = t232 as u32;
												t229[8 + j] = (t232 >> 32) as u32;
											}
											t226 = regs4(t229);
										} else {
											let t233: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
											let t234: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
											let t235 = cat_w(lo(t233), lo(t234));
											let t236 = splat64(x0b as usize as u64) + t235;
											let t237 = cat_w(lo(t236), hi(t236));
											t226 = i1191676f798a88c6(l, lid0, t219, t237, x19);
										}
										let t238 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t219, x1b, x1i, 1u32, t221, t238, t222, t223, t225, t226);
										x20 = 0u32;
										let mut t239 = t219;
										loop {
											let t240 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t239 = t239 & t240;
											if !any(&t239) { break; }
											let t241: u32;
											if ((x20) == (0u32)) {
												t241 = 34u32;
											} else {
												t241 = 36u32;
											}
											let t242: R<2>;
											let t243 = bits(&t239);
											if t243.count_ones() <= 2 {
												let t244 = words4(x8);
												let t245 = words2(x13);
												let mut t246 = [0u32; 8];
												let mut t247 = t243;
												while t247 != 0 {
													let j = t247.trailing_zeros() as usize;
													t247 &= t247 - 1;
													let t248 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t244[8 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], t241);
													t246[j] = vgetq_lane_u32::<0>(t248[0]);
												}
												t242 = regs2(t246);
											} else {
												t242 = i52a52a764aff6ca5(l, lid0, t239, x8, x13, t241);
											}
											x21 = t242;
											let t249 = ceq_r(x21, t6);
											let t250 = t239 & t249;
											if any(&t250) {
												let mut t251 = t250;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t251, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t252 = splat(18u32);
													res = bsl_r(t251, t252, res);
													live = live & !t251;
													t251 = t251 & live;
													if any(&t251) {
														let t253 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t251 = t251 & t253;
													}
													if !any(&t251) { break; }
												}
											}
											let t254 = t239 & live;
											if any(&t254) {
												let t255 = ix_on(t254, t0);
												let t256 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t255, 288);
												let t257 = sx64(x3);
												let t258 = sx64(x4);
												let t259 = cat_w(lo(x2), Z2);
												let t260 = splat64((x20 as i64) as u64);
												let t261 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t254, x1b, x1i, 2u32, t256, t259, t257, t258, t260, t261);
												let mut t262 = t254;
												loop {
													x22 = i0575b8974204a40c(l, lid0, t262, x0b, x0i, x1b, x1i, x21, &mut (*x7));
													let t263 = cne_r(x22, t6);
													let t264 = t262 & t263;
													{
														res = bsl_r(t264, x22, res);
														live = live & !t264;
													}
													t262 = t262 & live;
													if any(&t262) {
														let t265 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t262 = t262 & t265;
													}
													if !any(&t262) { break; }
												}
											}
											let t266 = t239 & live;
											let t267 = x20;
											x20 = x20.wrapping_add(1u32);
											t239 = t239 & live;
										}
									}
								}
								let t268 = t158 & live;
								if any(&t268) {
									let t269 = ix_on(t268, t0);
									let t270 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t269, 288);
									let t271 = sx64(x3);
									let t272 = sx64(x4);
									let t273 = cat_w(lo(x2), Z2);
									let t274 = splat64(((-1i32) as i64) as u64);
									let t275 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t268, x1b, x1i, 2u32, t270, t273, t271, t272, t274, t275);
									let t276 = i0575b8974204a40c(l, lid0, t268, x0b, x0i, x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t268, t276, res);
									live = live & !t268;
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
							let t283: R<4>;
							let t284 = bits(&live);
							if t284.count_ones() <= 2 {
								let t285 = words2(x11);
								let mut t286 = [0u32; 16];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t285[j]);
									let t289: u64 = t288 as u64;
									t286[j] = t289 as u32;
									t286[8 + j] = (t289 >> 32) as u32;
								}
								t283 = regs4(t286);
							} else {
								let t290: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
								let t291: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
								let t292 = cat_w(lo(t290), lo(t291));
								let t293 = splat64(x0b as usize as u64) + t292;
								let t294 = cat_w(lo(t293), hi(t293));
								t283 = i1191676f798a88c6(l, lid0, live, t294, x11);
							}
							let t295 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, t278, t295, t279, t280, t282, t283);
							x23 = 0u32;
							let mut t296 = live;
							loop {
								let t297 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t296 = t296 & t297;
								if !any(&t296) { break; }
								let t298: R<2>;
								if ((x23) == (0u32)) {
									t298 = x12;
								} else {
									t298 = x13;
								}
								x24 = t298;
								let t299 = ceq_r(x24, t6);
								let t300 = t296 & t299;
								if any(&t300) {
									let mut t301 = t300;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t301, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t302 = splat(12u32);
										res = bsl_r(t301, t302, res);
										live = live & !t301;
										t301 = t301 & live;
										if any(&t301) {
											let t303 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t301 = t301 & t303;
										}
										if !any(&t301) { break; }
									}
								}
								let t304 = t296 & live;
								if any(&t304) {
									let t305 = ix_on(t304, t0);
									let t306 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t305, 288);
									let t307 = sx64(x3);
									let t308 = sx64(x4);
									let t309 = cat_w(lo(x2), Z2);
									let t310 = splat64((x23 as i64) as u64);
									let t311 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t304, x1b, x1i, 2u32, t306, t309, t307, t308, t310, t311);
									let mut t312 = t304;
									loop {
										x25 = i0575b8974204a40c(l, lid0, t312, x0b, x0i, x1b, x1i, x24, &mut (*x7));
										let t313 = cne_r(x25, t6);
										let t314 = t312 & t313;
										{
											res = bsl_r(t314, x25, res);
											live = live & !t314;
										}
										t312 = t312 & live;
										if any(&t312) {
											let t315 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t312 = t312 & t315;
										}
										if !any(&t312) { break; }
									}
								}
								let t316 = t296 & live;
								let t317 = x23;
								x23 = x23.wrapping_add(1u32);
								t296 = t296 & live;
							}
							if any(&live) {
								res = bsl_r(live, t6, res);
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

/// `ch_pv_head_term`.
pub(super) unsafe fn ib5bfc82c45654d49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32, x4: &mut R<4>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
	let t1 = iota(x2i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t2, 56);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t1);
		let t8 = ld_u64(x2b as *const u8, t7, 56);
		let t9 = ix_on(t6, t1);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 56);
		let t11 = splat64(((-1i32) as i64) as u64);
		let t12 = splat64(((-1i32) as i64) as u64);
		let t13 = splat64((x3 as i64) as u64);
		x5 = ie1c1eedb49888e82(l, lid0, t6, x0, t8, t10, t11, t12, t13);
		let t14 = splat(4294967295u32);
		let t15 = ceq_r(x5, t14);
		let mut t16 = Z2;
		let t17 = t6 & t15;
		let t18 = t6 & !t15;
		{
			t16 = bsl_r(t17, t4, t16);
		}
		if any(&t18) {
			let t19 = ix_on(t18, t1);
			let t20 = ld_u64(x2b as *const u8, t19, 56);
			let t21 = cat_w(lo(x5), Z2);
			let t22 = ic09a6fd44be45b2f(l, lid0, t18, x0, t20, t21, &mut (*x4));
			t16 = bsl_r(t18, t22, t16);
		}
		res = bsl_r(t6, t16, res);
		live = live & !t6;
	}
	if any(&live) {
		let t23 = ix_on(live, t1);
		let t24 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t23, 56);
		let t25 = splat(1u32);
		let t26 = ceq_r(t24, t25);
		let t27 = live & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t28, 56);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i98363c20b1f87b0f(l, lid0, splat(u32::MAX), x1, t32[j], x3);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = regs4(t33);
			} else {
				let t37 = splat64(x1 as usize as u64);
				let t38 = splat(x3);
				t30 = ifba3bb829c85bc00(l, lid0, t27, t37, t29, t38);
			}
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t27, t30, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
			res = bsl_r(t27, t25, res);
			live = live & !t27;
		}
		if any(&live) {
			let t39 = ix_on(live, t1);
			let t40 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t39, 56);
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words2(t40);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t43[j], 12u32);
					t44[j] = t46;
				}
				t41 = regs2(t44);
			} else {
				let t47 = splat64(x1 as usize as u64);
				t41 = i1d6107b802806e0e(l, lid0, live, t47, t40, 12u32);
			}
			let t48 = splat(x3);
			let t49 = clt_r(t48, t41);
			let t50 = live & t49;
			if any(&t50) {
				let t51 = ix_on(t50, t1);
				let t52 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t51, 56);
				let t53: R<4>;
				let t54 = bits(&t50);
				if t54.count_ones() <= 2 {
					let t55 = words2(t52);
					let mut t56 = [0u32; 16];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t55[j], x3);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[8 + j] = (t59 >> 32) as u32;
					}
					t53 = regs4(t56);
				} else {
					let t60 = splat64(x1 as usize as u64);
					let t61 = splat(x3);
					t53 = i7210498683b14960(l, lid0, t50, t60, t52, t61);
				}
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t50, t53, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
				res = bsl_r(t50, t25, res);
				live = live & !t50;
			}
			if any(&live) {
				let t62 = ix_on(live, t1);
				let t63 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t62, 56);
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = words2(t63);
					let mut t67 = [0u32; 8];
					let mut t68 = t65;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t66[j], 4u32);
						t67[j] = t69;
					}
					t64 = regs2(t67);
				} else {
					let t70 = splat64(x1 as usize as u64);
					t64 = i1d6107b802806e0e(l, lid0, live, t70, t63, 4u32);
				}
				let t71 = ceq_r(t64, t25);
				let t72 = live & t71;
				if any(&t72) {
					let t73 = splat64(1i64 as u64);
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t72, t73, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
					let t74 = splat(5u32);
					res = bsl_r(t72, t74, res);
					live = live & !t72;
				}
				if any(&live) {
					let t75 = ix_on(live, t1);
					let t76 = ld_u64(x2b as *const u8, t75, 56);
					let t77 = ix_on(live, t1);
					let t78 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t77, 56);
					let t79 = ix_on(live, t1);
					let t80 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t79, 56);
					let t81: R<4>;
					let t82 = bits(&live);
					if t82.count_ones() <= 2 {
						let t83 = words2(t80);
						let mut t84 = [0u32; 16];
						let mut t85 = t82;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t83[j]);
							let t87: u64 = t86 as u64;
							t84[j] = t87 as u32;
							t84[8 + j] = (t87 >> 32) as u32;
						}
						t81 = regs4(t84);
					} else {
						let t88 = splat64(x1 as usize as u64);
						t81 = i1e933406717761bf(l, lid0, live, t88, t80);
					}
					let t89 = splat64(((-1i32) as i64) as u64);
					x6 = ie1c1eedb49888e82(l, lid0, live, x0, t76, t78, t81, t89, t0);
					let t90 = splat(4294967295u32);
					let t91 = ceq_r(x6, t90);
					let mut t92 = Z2;
					let t93 = live & t91;
					let t94 = live & !t91;
					{
						t92 = bsl_r(t93, t4, t92);
					}
					if any(&t94) {
						let t95 = ix_on(t94, t1);
						let t96 = ld_u64(x2b as *const u8, t95, 56);
						let t97 = cat_w(lo(x6), Z2);
						let t98 = ic09a6fd44be45b2f(l, lid0, t94, x0, t96, t97, &mut (*x4));
						t92 = bsl_r(t94, t98, t92);
					}
					res = bsl_r(live, t92, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `order_passes_inner`.
pub(super) unsafe fn ib5fcba6deeec45a2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i8bdebdaeceff3e6f(l, lid0, live, t11.as_ptr());
		let t13 = ic4e8741f44147df2(l, lid0, live, t11.as_ptr());
		icfd54ded0cd01f50(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `fx_capped`.
pub(super) unsafe fn ib6294ed1fdc3a1aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn ib63be0e191b3096d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `wv_gsum`.
#[inline]
pub(super) unsafe fn ib6414780d23e81f7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `seq_b`.
pub(super) unsafe fn ib6441c6d05f1949b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ic93a6a85e86a1c42(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = ifd164391b4825da7(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn ib692263e2367d2eb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_44: u32 = 0;
	let mut x22 = Z2;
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20 = clt_r(t18, t19);
		let t21 = iota(x21);
		let t22 = splat(x15_44);
		let t23 = clt_r(t21, t22);
		let t24 = t20 & t23;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t24, t27, t25);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = bsl_r(t26, t34, t25);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36 = cne_r(x22, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			let t40 = Z2;
			t37 = bsl_r(t38, t40, t37);
		}
		let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t35[r]))));
		let mut t43 = Z2;
		let t44 = !t42;
		{
			let t45 = splat(1u32);
			t43 = bsl_r(t42, t45, t43);
		}
		{
			let t46 = Z2;
			t43 = bsl_r(t44, t46, t43);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z2;
		let t50 = ceq_r(t48, t49);
		let t51 = live & t50;
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `sk_page_add`.
pub(super) unsafe fn ib6c1b771b1ad202b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i5bb967b4933df6de(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
pub(super) unsafe fn ib6e985dd9d3ad122(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = lda_u32(x0, live);
	return res;
}

/// `delta_key_col`.
pub(super) unsafe fn ib70510015526e4e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn ib7152969f18dc84c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = i94d9672ba2518313(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `fx_runs`.
pub(super) unsafe fn ib71c8d8ca96837e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5 = t4 + x2;
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t5[r])));
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t5[r])));
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i09ae6b003498f218(l, lid0, live, x0, t10);
	return res;
}

/// `member_kills`.
pub(super) unsafe fn ib725cf0252bc0c4d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = i28fec99b5698d5c6(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = i1a23bb16be0aab74(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib7298bf03358176c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = iafd14c18336caf38(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `pl_kf`.
pub(super) unsafe fn ib749dab2528b49a1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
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

/// `ch_pv_agg`.
pub(super) unsafe fn ib7524483d4d3c9fb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(x3, t2);
	let t4 = t1 | t3;
	let t5 = live & !t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = i0384e824da11eec9(l, lid0, t5, x0, x1, x3);
		let t8 = !t7;
		t6 = bsl_r(t5, t8, t6);
	}
	let t9 = live & t6;
	{
		res = bsl_r(t9, t2, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = iota(x2i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x2b.wrapping_add(36u64 as usize) as *const u8, t11, 128);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t13, 128);
		let t15 = i13051206617fb895(l, lid0, live, x0, x3);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(t12);
			let t20 = words2(t14);
			let t21 = words4(t15);
			let mut t22 = [0u32; 8];
			let mut t23 = t17;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i553c29d55e3e305d(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = regs2(t22);
		} else {
			t16 = id7f353cc16ff7e75(l, lid0, live, x1, t12, t14, t15);
		}
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `wv_wave`.
#[inline]
pub(super) unsafe fn ib7c12dc98e9d51e0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i5360d3009e6c665d(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_encplan_items_inner`.
pub(super) unsafe fn ib7c968bd5a72b3af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i06b16ff2d7decda8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i06b16ff2d7decda8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_ranges_items_n`.
pub(super) unsafe fn ib7ec651c79f235e7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

