//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_derived`.
pub(super) unsafe fn i716b424fdf467c2e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = ic456bd3858f50895(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = iccacc8b505a3d838(l, lid0, t0, a1, a0, x2);
		let t3 = t0 & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5 = i19d93625fe46e577(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = bsl_r(t3, t6, t4);
		}
		let t7 = t0 & t4;
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `clif_rows_col`.
pub(super) unsafe fn i71ceda5bf5278232(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i71d15240d8745ba2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `ch_before`.
pub(super) unsafe fn i71fc5231e12c376c(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wave_head_scan_inner`.
pub(super) unsafe fn i721007805503348c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z2; 29];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z4; 5];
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
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x20 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3155d5f1660c1e67(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17 = cne_r(t15, t16);
			let t18 = live & t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = regs2(t22);
				} else {
					t20 = i55481fb557eee282(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = bsl_r(t18, t20, t19);
			}
			let t25 = live & t19;
			{
				let t26 = x20;
				x20 = x20 - t25;
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = id97af64fc56f8a79(l, lid0, live, t28);
		x24 = splat(t29);
		let t30 = cgt_r(x20, t11);
		let t31 = live & t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33 = x24 + x20;
			let t34 = splat(32u32);
			let t35 = t34 * t33;
			let t36 = splat(480u32);
			let t37 = t36 + t35;
			let t38 = cat_w(lo(t37), Z2);
			let t39 = i232d6db3e563b71e(l, lid0, t31, arg5, 14u32, t38);
			let t40 = !t39;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = live & t32;
		{
			live = live & !t41;
		}
		if any(&live) {
			x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z2;
					let t44 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = t43 | live;
					}
					let t45: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t43[r])));
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = bsl_r(t45, t46, x27);
						let t47: R<4>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 16];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[8 + j] = (t53 >> 32) as u32;
							}
							t47 = regs4(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = if760e5411abc21d8(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<2>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = words4(x29);
							let mut t60 = [0u32; 8];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = regs2(t60);
						} else {
							t57 = idf1bf0d3e4699a50(l, lid0, t45, x29);
						}
						let t63 = t45 & t57;
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67 = x26 + t66;
							x26 = bsl_r(t63, t67, x26);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = regs2(t72);
					} else {
						let t75 = i5970ec8cf571d498(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77 = clt_r(t76, t70);
					t69 = t69 & t77;
					if !any(&t69) { break; }
					let t78: R<2>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 8];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = regs2(t80);
					} else {
						let t83 = i4e5e03d51a50f3d7(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85 = cne_r(x31, t84);
					let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x31[r], vdupq_n_s32(-3))));
					let t87 = splat(x18);
					let t88 = ceq_r(t86, t87);
					let t89 = t85 & t88;
					let t90 = t69 & t89;
					let mut t91: R<2> = t89;
					if any(&t90) {
						let t92: R<2>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = words2(x31);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = regs2(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i8012ae76150c141c(l, lid0, t90, t98, x31);
						}
						t91 = bsl_r(t90, t92, t91);
					}
					let t99 = t69 & t91;
					if any(&t99) {
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = regs2(t102);
						} else {
							let t105 = i4e5e03d51a50f3d7(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<2>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = words2(t100);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = regs2(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = if026991bc18d4f25(l, lid0, t99, t112, t100);
						}
						let t113 = x26 + t106;
						x26 = bsl_r(t99, t113, x26);
					}
					let t114 = t69 & live;
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116 = live & x27;
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = words2(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = words2(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words2(x32);
								t123[j] = x32_j as u32;
								x32 = regs2(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125 = t124 * x26;
						let t126 = clt_r(x32, t125);
						t118 = t118 & t126;
						if !any(&t118) { break; }
						let t127 = x32 * t124;
						x32 = bsl_r(t118, t127, x32);
					}
					x33 = t11;
					let t128: R<2>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = words2(x32);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = regs2(t131);
					} else {
						t128 = i74cc5bcae0ac2465(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135 = t128 + t134;
					let t136 = splat(160u32);
					x34 = t135 + t136;
					let t137: R<2>;
					let t138 = bits(&t116);
					if t138.count_ones() <= 2 {
						let mut t139 = [0u32; 8];
						let mut t140 = t138;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = i0c3917fae9733cd8(l, lid0, splat(u32::MAX), x11);
							t139[j] = t141;
						}
						t137 = regs2(t139);
					} else {
						let t142 = i0c3917fae9733cd8(l, lid0, t116, x11);
						t137 = splat(t142);
					}
					x35 = t137;
					x36 = 0u32;
					let mut t143 = t116;
					loop {
						let t144 = splat(x36);
						let t145 = clt_r(t144, x35);
						t143 = t143 & t145;
						if !any(&t143) { break; }
						let mut t146 = Z2;
						let t147: R<2>;
						let t148 = bits(&t143);
						if t148.count_ones() <= 2 {
							let mut t149 = [0u32; 8];
							let mut t150 = t148;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x11, x36);
								t149[j] = t151;
							}
							t147 = regs2(t149);
						} else {
							let t152 = ifc2dc792248371e5(l, lid0, t143, x11, x36);
							t147 = splat(t152);
						}
						let t153: R<2>;
						let t154 = bits(&t143);
						if t154.count_ones() <= 2 {
							let t155 = words2(t147);
							let mut t156 = [0u32; 8];
							let mut t157 = t154;
							while t157 != 0 {
								let j = t157.trailing_zeros() as usize;
								t157 &= t157 - 1;
								let t158 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t155[j]);
								t156[j] = t158;
							}
							t153 = regs2(t156);
						} else {
							let t159 = splat64(x11 as usize as u64);
							t153 = i3235ebf0dfd9f4aa(l, lid0, t143, t159, t147);
						}
						let t160 = splat(24u32);
						let t161 = t153 + t160;
						let t162 = ix_on(t143, t161);
						x37 = ld_u32(x11 as *const u8, t162, 1);
						x38 = 1u32;
						let mut t163 = t143;
						loop {
							let t164 = splat(x38);
							let t165 = clt_r(t164, x37);
							t163 = t163 & t165;
							if !any(&t163) { break; }
							let mut t166 = Z2;
							let t167: R<2>;
							let t168 = bits(&t163);
							if t168.count_ones() <= 2 {
								let mut t169 = [0u32; 8];
								let mut t170 = t168;
								while t170 != 0 {
									let j = t170.trailing_zeros() as usize;
									t170 &= t170 - 1;
									let t171 = iee72b981b358870e(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t169[j] = vgetq_lane_u32::<0>(t171[0]);
								}
								t167 = regs2(t169);
							} else {
								t167 = iee72b981b358870e(l, lid0, t163, x11, x14, x18, x36, x38);
							}
							x39 = t167;
							let t172 = ceq_r(x39, t11);
							let t173 = t163 & !t172;
							let mut t174: R<2> = t172;
							if any(&t173) {
								let t175: R<2>;
								let t176 = bits(&t173);
								if t176.count_ones() <= 2 {
									let t177 = words2(x39);
									let mut t178 = [0u32; 8];
									let mut t179 = t176;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										let t180 = ibb38890e5d72d4af(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t177[j]);
										t178[j] = vgetq_lane_u32::<0>(t180[0]);
									}
									t175 = regs2(t178);
								} else {
									t175 = i499a6fae6da17f07(l, lid0, t173, x11, x14, x18, x36, x38, x39);
								}
								let t181 = !t175;
								t174 = bsl_r(t173, t181, t174);
							}
							let t182 = t163 & t174;
							if any(&t182) {
								t166 = t166 | t182;
							}
							let t183: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t163[r], live[r]), t166[r])));
							if any(&t183) {
								let t184 = splat(1u32);
								let t185 = x39 - t184;
								let t186 = splat(255u32);
								let t187 = t185 & t186;
								let t188 = splat(5u32);
								let t189 = t188 + t187;
								let t190 = ix_on(t183, t189);
								let t191 = arg1 as *const u32;
								let mut t192 = Z2;
								let t193 = words2(t190);
								t192 = ldj_u32(|j| t191.add(t193[j] as usize) as *const u8);
								let t194: R<4>;
								let t195 = bits(&t183);
								if t195.count_ones() <= 2 {
									let t196 = words2(t192);
									let mut t197 = [0u32; 16];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t196[j]);
										let t200: u64 = t199 as usize as u64;
										t197[j] = t200 as u32;
										t197[8 + j] = (t200 >> 32) as u32;
									}
									t194 = regs4(t197);
								} else {
									let t201 = splat64(arg0 as usize as u64);
									t194 = i09ae6b003498f218(l, lid0, t183, t201, t192);
								}
								x40 = t194;
								let t202 = addrs_w(x40, t183);
								let t203: R<2>;
								let t204 = bits(&t183);
								if t204.count_ones() <= 2 {
									let t205 = words4(x40);
									let mut t206 = [0u32; 8];
									let mut t207 = t204;
									while t207 != 0 {
										let j = t207.trailing_zeros() as usize;
										t207 &= t207 - 1;
										let t208 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8);
										t206[j] = if t208 { u32::MAX } else { 0 };
									}
									t203 = regs2(t206);
								} else {
									t203 = idf1bf0d3e4699a50(l, lid0, t183, x40);
								}
								let mut t209 = Z2;
								let t210 = t183 & t203;
								let t211 = t183 & !t203;
								{
									let t212 = x40 + splat64(332u64);
									let t213: [usize; 8] = core::array::from_fn(|j| t202[j].wrapping_add(332u64 as u64 as usize));
									let t214 = ldj_u32(|j| (t213[j] as *const u8) as *const u8);
									t209 = bsl_r(t210, t214, t209);
								}
								{
									t209 = bsl_r(t211, t11, t209);
								}
								x41 = t209;
								x42 = t117;
								let mut t215 = t183;
								loop {
									let t216 = bits(&t215);
									if t216.count_ones() <= 2 {
										let mut t217 = t216;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = words2(x41);
											let mut x41_j: u32 = t218[j];
											let t219 = words2(x42);
											let mut x42_j: u32 = t219[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t220 = words2(x42);
											t220[j] = x42_j as u32;
											x42 = regs2(t220);
										}
										break;
									}
									let t221 = splat(2u32);
									let t222 = t221 * x41;
									let t223 = clt_r(x42, t222);
									t215 = t215 & t223;
									if !any(&t215) { break; }
									let t224 = x42 * t221;
									x42 = bsl_r(t215, t224, x42);
								}
								let t225 = x33;
								x33 = x33 - t183;
								let t226 = x42 + x41;
								let t227 = t134 * t226;
								let t228 = x34 + t227;
								x34 = bsl_r(t183, t228, x34);
							}
							let t229 = t163 & live;
							let t230 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t231 = t143 & live;
						let t232 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t233 = splat(8u32);
					let t234 = cgt_r(x33, t233);
					let t235 = t116 & t234;
					if any(&t235) {
						ie156a8186161e7b1(l, lid0, t235, x25, arg5, 5u32);
						live = live & !t235;
					}
					let t236 = t116 & live;
					if any(&t236) {
						let t237 = cat_w(lo(x34), Z2);
						let t238 = i232d6db3e563b71e(l, lid0, t236, arg5, 15u32, t237);
						let t239 = !t238;
						let t240 = t236 & t239;
						{
							live = live & !t240;
						}
						let t241 = t236 & live;
						if any(&t241) {
							let t242: R<4>;
							let t243 = bits(&t241);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 16];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t247: u64 = t246 as usize as u64;
									t244[j] = t247 as u32;
									t244[8 + j] = (t247 >> 32) as u32;
								}
								t242 = regs4(t244);
							} else {
								let t248 = if760e5411abc21d8(l, lid0, t241, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t242 = splat64(t248 as usize as u64);
							}
							x43 = t242;
							let t249 = addrs_w(x43, t241);
							x44 = 0u32;
							let mut t250 = t241;
							loop {
								let t251 = splat(x44);
								let t252 = clt_r(t251, x32);
								t250 = t250 & t252;
								if !any(&t250) { break; }
								let t253 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t254: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t253, t250, t11);
								let t255 = t250 & live;
								let t256 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t257 = x43 + splat64(320u64);
							let t258: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t257, t241, x32);
							let t259: R<2>;
							let t260 = bits(&t241);
							if t260.count_ones() <= 2 {
								let t261 = words2(x32);
								let mut t262 = [0u32; 8];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t261[j]);
									t262[j] = t264;
								}
								t259 = regs2(t262);
							} else {
								t259 = i74cc5bcae0ac2465(l, lid0, t241, x32);
							}
							let t265: R<2> = lo(t259);
							let t266 = x43 + cat_w(t265, Z2);
							sta_u32(t266, t241, x33);
							x45 = t11;
							let t267: R<2>;
							let t268 = bits(&t241);
							if t268.count_ones() <= 2 {
								let t269 = words2(x32);
								let mut t270 = [0u32; 8];
								let mut t271 = t268;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t269[j]);
									t270[j] = t272;
								}
								t267 = regs2(t270);
							} else {
								t267 = i74cc5bcae0ac2465(l, lid0, t241, x32);
							}
							let t273 = t267 + t134;
							x46 = t273 + t136;
							x47 = 0u32;
							let mut t274 = t241;
							loop {
								let t275 = splat(x47);
								let t276 = clt_r(t275, x35);
								t274 = t274 & t276;
								if !any(&t274) { break; }
								let mut t277 = Z2;
								let t278: R<2>;
								let t279 = bits(&t274);
								if t279.count_ones() <= 2 {
									let mut t280 = [0u32; 8];
									let mut t281 = t279;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x11, x47);
										t280[j] = t282;
									}
									t278 = regs2(t280);
								} else {
									let t283 = ifc2dc792248371e5(l, lid0, t274, x11, x47);
									t278 = splat(t283);
								}
								let t284: R<2>;
								let t285 = bits(&t274);
								if t285.count_ones() <= 2 {
									let t286 = words2(t278);
									let mut t287 = [0u32; 8];
									let mut t288 = t285;
									while t288 != 0 {
										let j = t288.trailing_zeros() as usize;
										t288 &= t288 - 1;
										let t289 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t286[j]);
										t287[j] = t289;
									}
									t284 = regs2(t287);
								} else {
									let t290 = splat64(x11 as usize as u64);
									t284 = i3235ebf0dfd9f4aa(l, lid0, t274, t290, t278);
								}
								let t291 = splat(24u32);
								let t292 = t284 + t291;
								let t293 = ix_on(t274, t292);
								x48 = ld_u32(x11 as *const u8, t293, 1);
								x49 = 1u32;
								let mut t294 = t274;
								loop {
									let t295 = splat(x49);
									let t296 = clt_r(t295, x48);
									t294 = t294 & t296;
									if !any(&t294) { break; }
									let mut t297 = Z2;
									let t298: R<2>;
									let t299 = bits(&t294);
									if t299.count_ones() <= 2 {
										let mut t300 = [0u32; 8];
										let mut t301 = t299;
										while t301 != 0 {
											let j = t301.trailing_zeros() as usize;
											t301 &= t301 - 1;
											let t302 = iee72b981b358870e(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t300[j] = vgetq_lane_u32::<0>(t302[0]);
										}
										t298 = regs2(t300);
									} else {
										t298 = iee72b981b358870e(l, lid0, t294, x11, x14, x18, x47, x49);
									}
									x50 = t298;
									let t303 = ceq_r(x50, t11);
									let t304 = t294 & !t303;
									let mut t305: R<2> = t303;
									if any(&t304) {
										let t306: R<2>;
										let t307 = bits(&t304);
										if t307.count_ones() <= 2 {
											let t308 = words2(x50);
											let mut t309 = [0u32; 8];
											let mut t310 = t307;
											while t310 != 0 {
												let j = t310.trailing_zeros() as usize;
												t310 &= t310 - 1;
												let t311 = ibb38890e5d72d4af(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t308[j]);
												t309[j] = vgetq_lane_u32::<0>(t311[0]);
											}
											t306 = regs2(t309);
										} else {
											t306 = i499a6fae6da17f07(l, lid0, t304, x11, x14, x18, x47, x49, x50);
										}
										let t312 = !t306;
										t305 = bsl_r(t304, t312, t305);
									}
									let t313 = t294 & t305;
									if any(&t313) {
										t297 = t297 | t313;
									}
									let t314: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t294[r], live[r]), t297[r])));
									if any(&t314) {
										let t315 = splat(1u32);
										let t316 = x50 - t315;
										let t317 = splat(255u32);
										x51 = t316 & t317;
										let t318: R<2>;
										let t319 = bits(&t314);
										if t319.count_ones() <= 2 {
											let t320 = words2(x32);
											let mut t321 = [0u32; 8];
											let mut t322 = t319;
											while t322 != 0 {
												let j = t322.trailing_zeros() as usize;
												t322 &= t322 - 1;
												let t323 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t320[j]);
												t321[j] = t323;
											}
											t318 = regs2(t321);
										} else {
											t318 = i74cc5bcae0ac2465(l, lid0, t314, x32);
										}
										let t324 = t318 + t134;
										let t325 = splat(20u32);
										let t326 = t325 * x45;
										x52 = t324 + t326;
										let t327 = splat(5u32);
										let t328 = t327 + x51;
										let t329 = ix_on(t314, t328);
										let t330 = arg1 as *const u32;
										let mut t331 = Z2;
										let t332 = words2(t329);
										t331 = ldj_u32(|j| t330.add(t332[j] as usize) as *const u8);
										let t333: R<4>;
										let t334 = bits(&t314);
										if t334.count_ones() <= 2 {
											let t335 = words2(t331);
											let mut t336 = [0u32; 16];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t335[j]);
												let t339: u64 = t338 as usize as u64;
												t336[j] = t339 as u32;
												t336[8 + j] = (t339 >> 32) as u32;
											}
											t333 = regs4(t336);
										} else {
											let t340 = splat64(arg0 as usize as u64);
											t333 = i09ae6b003498f218(l, lid0, t314, t340, t331);
										}
										x53 = t333;
										let t341 = addrs_w(x53, t314);
										let t342: R<2>;
										let t343 = bits(&t314);
										if t343.count_ones() <= 2 {
											let t344 = words4(x53);
											let mut t345 = [0u32; 8];
											let mut t346 = t343;
											while t346 != 0 {
												let j = t346.trailing_zeros() as usize;
												t346 &= t346 - 1;
												let t347 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t344[8 + j] as u64) << 32 | t344[j] as u64) as usize as *const u8);
												t345[j] = if t347 { u32::MAX } else { 0 };
											}
											t342 = regs2(t345);
										} else {
											t342 = idf1bf0d3e4699a50(l, lid0, t314, x53);
										}
										let mut t348 = Z2;
										let t349 = t314 & t342;
										let t350 = t314 & !t342;
										{
											let t351 = x53 + splat64(332u64);
											let t352: [usize; 8] = core::array::from_fn(|j| t341[j].wrapping_add(332u64 as u64 as usize));
											let t353 = ldj_u32(|j| (t352[j] as *const u8) as *const u8);
											t348 = bsl_r(t349, t353, t348);
										}
										{
											t348 = bsl_r(t350, t11, t348);
										}
										x54 = t348;
										x55 = t117;
										let mut t354 = t314;
										loop {
											let t355 = bits(&t354);
											if t355.count_ones() <= 2 {
												let mut t356 = t355;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = words2(x54);
													let mut x54_j: u32 = t357[j];
													let t358 = words2(x55);
													let mut x55_j: u32 = t358[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t359 = words2(x55);
													t359[j] = x55_j as u32;
													x55 = regs2(t359);
												}
												break;
											}
											let t360 = splat(2u32);
											let t361 = t360 * x54;
											let t362 = clt_r(x55, t361);
											t354 = t354 & t362;
											if !any(&t354) { break; }
											let t363 = x55 * t360;
											x55 = bsl_r(t354, t363, x55);
										}
										let t364 = x52 + t11;
										let t365: R<2> = lo(t364);
										let t366 = x43 + cat_w(t365, Z2);
										sta_u32(t366, t314, x51);
										let t367 = x50 - t315;
										let t368: R<2> = R(core::array::from_fn(|r| vshlq_u32(t367[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t369 = x52 + t134;
										let t370: R<2> = lo(t369);
										let t371 = x43 + cat_w(t370, Z2);
										sta_u32(t371, t314, t368);
										let t372 = x52 + t233;
										let t373: R<2> = lo(t372);
										let t374 = x43 + cat_w(t373, Z2);
										sta_u32(t374, t314, x55);
										let t375 = splat(12u32);
										let t376 = x52 + t375;
										let t377: R<2> = lo(t376);
										let t378 = x43 + cat_w(t377, Z2);
										sta_u32(t378, t314, x46);
										let t379 = t134 * x55;
										let t380 = x46 + t379;
										let t381 = x52 + t117;
										let t382: R<2> = lo(t381);
										let t383 = x43 + cat_w(t382, Z2);
										sta_u32(t383, t314, t380);
										x56 = 0u32;
										let mut t384 = t314;
										loop {
											let t385 = splat(x56);
											let t386 = clt_r(t385, x55);
											t384 = t384 & t386;
											if !any(&t384) { break; }
											let t387 = splat(4u32.wrapping_mul(x56));
											let t388 = x46 + t387;
											let t389: R<2> = lo(t388);
											let t390 = x43 + cat_w(t389, Z2);
											sta_u32(t390, t384, t11);
											let t391 = t384 & live;
											let t392 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t393 = x55 + x54;
										let t394 = t134 * t393;
										let t395 = x46 + t394;
										x46 = bsl_r(t314, t395, x46);
										let t396 = x45;
										x45 = x45 - t314;
									}
									let t397 = t294 & live;
									let t398 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t399 = t274 & live;
								let t400 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t401 = bits(&t241);
							if t401 != 0 {
							    let j = 31 - t401.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t402 = live;
				loop {
					let t403 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t402 = t402 & t403;
					if !any(&t402) { break; }
					let mut t404 = Z2;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = i4f375a4b4ae62b3d(l, lid0, t402, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t405 = splat(4294967295u32);
						let t406 = cne_r(x60, t405);
						let t407 = t402 & t406;
						let mut t408: R<2> = t406;
						if any(&t407) {
							let t409: R<2>;
							let t410 = bits(&t407);
							if t410.count_ones() <= 2 {
								let mut t411 = [0u32; 8];
								let mut t412 = t410;
								while t412 != 0 {
									let j = t412.trailing_zeros() as usize;
									t412 &= t412 - 1;
									let t413 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t411[j] = vgetq_lane_u32::<0>(t413[0]);
								}
								t409 = regs2(t411);
							} else {
								t409 = i32dd34eb1ed10d30(l, lid0, t407, x11, x14, x15, x59, x17);
							}
							let t414 = splat(x57);
							let t415 = ceq_r(t409, t414);
							t408 = bsl_r(t407, t415, t408);
						}
						let t416 = t402 & t408;
						if any(&t416) {
							let t417: R<2>;
							let t418 = bits(&t416);
							if t418.count_ones() <= 2 {
								let t419 = words2(x60);
								let mut t420 = [0u32; 8];
								let mut t421 = t418;
								while t421 != 0 {
									let j = t421.trailing_zeros() as usize;
									t421 &= t421 - 1;
									let t422 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t419[j]);
									t420[j] = t422;
								}
								t417 = regs2(t420);
							} else {
								t417 = i0fa3f854973ec0ad(l, lid0, t416, x16, x60);
							}
							let t423 = x58 + t417;
							x58 = bsl_r(t416, t423, x58);
						}
						let t424 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t425 = ceq_r(x58, t11);
					let t426 = t402 & t425;
					if any(&t426) {
						t404 = t404 | t426;
					}
					let t427: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t402[r], live[r]), t404[r])));
					if any(&t427) {
						let t428: R<4>;
						let t429 = bits(&t427);
						if t429.count_ones() <= 2 {
							let mut t430 = [0u32; 16];
							let mut t431 = t429;
							while t431 != 0 {
								let j = t431.trailing_zeros() as usize;
								t431 &= t431 - 1;
								let t432: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t433 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t432);
								let t434: u64 = t433 as usize as u64;
								t430[j] = t434 as u32;
								t430[8 + j] = (t434 >> 32) as u32;
							}
							t428 = regs4(t430);
						} else {
							let t435: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t436 = if760e5411abc21d8(l, lid0, t427, arg0, t435);
							t428 = splat64(t436 as usize as u64);
						}
						x61 = ifdd8b38b53c3bef1(l, lid0, t427, t428, x58);
						let t437 = splat(4294967295u32);
						let t438 = ceq_r(x61, t437);
						let mut t439 = Z2;
						let t440 = t427 & t438;
						let t441 = t427 & !t438;
						{
							let t442 = splat(268435455u32);
							t439 = bsl_r(t440, t442, t439);
						}
						{
							t439 = bsl_r(t441, x61, t439);
						}
						x62 = t439;
						x63 = 0u32;
						let mut t443 = t427;
						loop {
							let t444 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t443 = t443 & t444;
							if !any(&t443) { break; }
							let mut t445 = Z2;
							x64 = i4f375a4b4ae62b3d(l, lid0, t443, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t446 = ceq_r(x64, t437);
							let t447 = t443 & !t446;
							let mut t448: R<2> = t446;
							if any(&t447) {
								let t449: R<2>;
								let t450 = bits(&t447);
								if t450.count_ones() <= 2 {
									let mut t451 = [0u32; 8];
									let mut t452 = t450;
									while t452 != 0 {
										let j = t452.trailing_zeros() as usize;
										t452 &= t452 - 1;
										let t453 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t451[j] = vgetq_lane_u32::<0>(t453[0]);
									}
									t449 = regs2(t451);
								} else {
									t449 = i32dd34eb1ed10d30(l, lid0, t447, x11, x14, x15, x63, x17);
								}
								let t454 = splat(x57);
								let t455 = cne_r(t449, t454);
								t448 = bsl_r(t447, t455, t448);
							}
							let t456 = t443 & !t448;
							let mut t457: R<2> = t448;
							if any(&t456) {
								let t458: R<2>;
								let t459 = bits(&t456);
								if t459.count_ones() <= 2 {
									let t460 = words2(x64);
									let mut t461 = [0u32; 8];
									let mut t462 = t459;
									while t462 != 0 {
										let j = t462.trailing_zeros() as usize;
										t462 &= t462 - 1;
										let t463 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t460[j]);
										t461[j] = t463;
									}
									t458 = regs2(t461);
								} else {
									t458 = i0fa3f854973ec0ad(l, lid0, t456, x16, x64);
								}
								let t464 = ceq_r(t458, t11);
								t457 = bsl_r(t456, t464, t457);
							}
							let t465 = t443 & t457;
							if any(&t465) {
								t445 = t445 | t465;
							}
							let t466: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t443[r], live[r]), t445[r])));
							if any(&t466) {
								let t467 = splat(4u32);
								let t468 = t467 * x64;
								let t469 = splat(3u32);
								let t470 = t468 + t469;
								let t471 = t467 * t470;
								let t472 = splat(384u32);
								let t473 = t472 + t471;
								let t474 = words2(t473);
								stj_u32(t466, x62, |j| (x16 as *mut u8).add(t474[j] as usize * 1));
								let t475 = splat(268435455u32);
								let t476 = cne_r(x62, t475);
								let t477 = t466 & t476;
								if any(&t477) {
									let t478: R<2>;
									let t479 = bits(&t477);
									if t479.count_ones() <= 2 {
										let t480 = words2(x64);
										let mut t481 = [0u32; 8];
										let mut t482 = t479;
										while t482 != 0 {
											let j = t482.trailing_zeros() as usize;
											t482 &= t482 - 1;
											let t483 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t480[j]);
											t481[j] = t483;
										}
										t478 = regs2(t481);
									} else {
										t478 = i0fa3f854973ec0ad(l, lid0, t477, x16, x64);
									}
									let t484 = x62 + t478;
									x62 = bsl_r(t477, t484, x62);
									let t485: R<2>;
									let t486 = bits(&t477);
									if t486.count_ones() <= 2 {
										let t487 = words2(x64);
										let mut t488 = [0u32; 8];
										let mut t489 = t486;
										while t489 != 0 {
											let j = t489.trailing_zeros() as usize;
											t489 &= t489 - 1;
											let t490 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t487[j]);
											t488[j] = t490;
										}
										t485 = regs2(t488);
									} else {
										t485 = i0fa3f854973ec0ad(l, lid0, t477, x16, x64);
									}
									let t491: R<2> = lo(t485);
									let t492 = x22 + cat_w(t491, Z2);
									x22 = bsl_w(t477, t492, x22);
								}
							}
							let t493 = t443 & live;
							let t494 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t495 = t402 & live;
					let t496 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t497 = live;
				loop {
					let t498 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t497 = t497 & t498;
					if !any(&t497) { break; }
					let mut t499 = Z2;
					let t500: R<2>;
					let t501 = bits(&t497);
					if t501.count_ones() <= 2 {
						let mut t502 = [0u32; 8];
						let mut t503 = t501;
						while t503 != 0 {
							let j = t503.trailing_zeros() as usize;
							t503 &= t503 - 1;
							let t504 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t502[j] = vgetq_lane_u32::<0>(t504[0]);
						}
						t500 = regs2(t502);
					} else {
						t500 = i343a98448a0b0659(l, lid0, t497, x11, x14, x15, x65, x17, x18);
					}
					let t505 = splat(4294967295u32);
					let t506 = ceq_r(t500, t505);
					let t507 = t497 & !t506;
					let mut t508: R<2> = t506;
					if any(&t507) {
						let t509: R<2>;
						let t510 = bits(&t507);
						if t510.count_ones() <= 2 {
							let mut t511 = [0u32; 8];
							let mut t512 = t510;
							while t512 != 0 {
								let j = t512.trailing_zeros() as usize;
								t512 &= t512 - 1;
								let t513 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t511[j] = vgetq_lane_u32::<0>(t513[0]);
							}
							t509 = regs2(t511);
						} else {
							t509 = i55481fb557eee282(l, lid0, t507, x11, x14, x15, x65, x17);
						}
						let t514 = !t509;
						t508 = bsl_r(t507, t514, t508);
					}
					let t515 = t497 & t508;
					if any(&t515) {
						t499 = t499 | t515;
					}
					let t516: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t497[r], live[r]), t499[r])));
					if any(&t516) {
						let t517 = splat(1610612736u32);
						let t518 = t517 | x24;
						let t519: R<2>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 8];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t521[j] = t523;
							}
							t519 = regs2(t521);
						} else {
							let t524 = i42df9b8a8d868343(l, lid0, t516, x15, x65, 3u32);
							t519 = splat(t524);
						}
						let t525 = words2(t519);
						stj_u32(t516, t518, |j| (x15 as *mut u8).add(t525[j] as usize * 1));
						let t526 = x24;
						x24 = x24 - t516;
					}
					let t527 = t497 & live;
					let t528 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t529 = bits(&live);
				if t529 != 0 {
				    let j = 31 - t529.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x24)[j]);
				}
				x66 = 0u32;
				let mut t530 = live;
				loop {
					let t531 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t530 = t530 & t531;
					if !any(&t530) { break; }
					let mut t532 = Z2;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t533: R<2>;
						let t534 = bits(&t530);
						if t534.count_ones() <= 2 {
							let mut t535 = [0u32; 8];
							let mut t536 = t534;
							while t536 != 0 {
								let j = t536.trailing_zeros() as usize;
								t536 &= t536 - 1;
								let t537 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t535[j] = vgetq_lane_u32::<0>(t537[0]);
							}
							t533 = regs2(t535);
						} else {
							t533 = i343a98448a0b0659(l, lid0, t530, x11, x14, x15, x68, x17, x18);
						}
						let t538 = splat(x66);
						let t539 = ceq_r(t533, t538);
						let t540 = t530 & t539;
						let mut t541: R<2> = t539;
						if any(&t540) {
							let t542: R<2>;
							let t543 = bits(&t540);
							if t543.count_ones() <= 2 {
								let mut t544 = [0u32; 8];
								let mut t545 = t543;
								while t545 != 0 {
									let j = t545.trailing_zeros() as usize;
									t545 &= t545 - 1;
									let t546 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t544[j] = vgetq_lane_u32::<0>(t546[0]);
								}
								t542 = regs2(t544);
							} else {
								t542 = i55481fb557eee282(l, lid0, t540, x11, x14, x15, x68, x17);
							}
							let t547 = !t542;
							t541 = bsl_r(t540, t547, t541);
						}
						let t548 = t530 & t541;
						{
							let t549 = x67;
							x67 = x67 - t548;
						}
						let t550 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t551 = ceq_r(x67, t11);
					let t552 = t530 & t551;
					if any(&t552) {
						t532 = t532 | t552;
					}
					let t553: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t530[r], live[r]), t532[r])));
					if any(&t553) {
						let t554: R<4>;
						let t555 = bits(&t553);
						if t555.count_ones() <= 2 {
							let mut t556 = [0u32; 16];
							let mut t557 = t555;
							while t557 != 0 {
								let j = t557.trailing_zeros() as usize;
								t557 &= t557 - 1;
								let t558: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t559 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t558);
								let t560: u64 = t559 as usize as u64;
								t556[j] = t560 as u32;
								t556[8 + j] = (t560 >> 32) as u32;
							}
							t554 = regs4(t556);
						} else {
							let t561: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t562 = if760e5411abc21d8(l, lid0, t553, arg0, t561);
							t554 = splat64(t562 as usize as u64);
						}
						x69 = ifdd8b38b53c3bef1(l, lid0, t553, t554, x67);
						let t563 = splat(4294967295u32);
						let t564 = ceq_r(x69, t563);
						let mut t565 = Z2;
						let t566 = t553 & t564;
						let t567 = t553 & !t564;
						{
							let t568 = splat(268435455u32);
							t565 = bsl_r(t566, t568, t565);
						}
						{
							t565 = bsl_r(t567, x69, t565);
						}
						x70 = t565;
						x71 = 0u32;
						let mut t569 = t553;
						loop {
							let t570 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t569 = t569 & t570;
							if !any(&t569) { break; }
							let mut t571 = Z2;
							let t572: R<2>;
							let t573 = bits(&t569);
							if t573.count_ones() <= 2 {
								let mut t574 = [0u32; 8];
								let mut t575 = t573;
								while t575 != 0 {
									let j = t575.trailing_zeros() as usize;
									t575 &= t575 - 1;
									let t576 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t574[j] = vgetq_lane_u32::<0>(t576[0]);
								}
								t572 = regs2(t574);
							} else {
								t572 = i343a98448a0b0659(l, lid0, t569, x11, x14, x15, x71, x17, x18);
							}
							let t577 = splat(x66);
							let t578 = cne_r(t572, t577);
							let t579 = t569 & !t578;
							let mut t580: R<2> = t578;
							if any(&t579) {
								let t581: R<2>;
								let t582 = bits(&t579);
								if t582.count_ones() <= 2 {
									let mut t583 = [0u32; 8];
									let mut t584 = t582;
									while t584 != 0 {
										let j = t584.trailing_zeros() as usize;
										t584 &= t584 - 1;
										let t585 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t583[j] = vgetq_lane_u32::<0>(t585[0]);
									}
									t581 = regs2(t583);
								} else {
									t581 = i55481fb557eee282(l, lid0, t579, x11, x14, x15, x71, x17);
								}
								t580 = bsl_r(t579, t581, t580);
							}
							let t586 = t569 & t580;
							if any(&t586) {
								t571 = t571 | t586;
							}
							let t587: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t569[r], live[r]), t571[r])));
							if any(&t587) {
								let t588 = splat(1610612736u32);
								let t589 = t588 | x70;
								let t590: R<2>;
								let t591 = bits(&t587);
								if t591.count_ones() <= 2 {
									let mut t592 = [0u32; 8];
									let mut t593 = t591;
									while t593 != 0 {
										let j = t593.trailing_zeros() as usize;
										t593 &= t593 - 1;
										let t594 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t592[j] = t594;
									}
									t590 = regs2(t592);
								} else {
									let t595 = i42df9b8a8d868343(l, lid0, t587, x15, x71, 3u32);
									t590 = splat(t595);
								}
								let t596 = words2(t590);
								stj_u32(t587, t589, |j| (x15 as *mut u8).add(t596[j] as usize * 1));
								let t597 = splat(268435455u32);
								let t598 = cne_r(x70, t597);
								let t599 = t587 & t598;
								{
									let t600 = x70;
									x70 = x70 - t599;
									let t601 = x22 + splat64(1u64);
									let t602 = x22;
									x22 = bsl_w(t599, t601, x22);
								}
							}
							let t603 = t569 & live;
							let t604 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t605 = t530 & live;
					let t606 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t607 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t608 = words4(t607);
				let t609 = bits(&live);
				if t609 != 0 { let j = 31 - t609.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t608[8 + j] as u64) << 32 | t608[j] as u64); }
			}
		}
	}
}

/// `k0_index_one`.
pub(super) unsafe fn i721977ba6ac56a3d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = id5f3bfe3600ac355(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7 = t6 * x5;
		let t8: R<2> = lo(t7);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z2);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z2;
		let t12 = ife9d57c6dc79fc4e(l, lid0, t4, t10, t11, x1);
		let t13 = ceq_r(t12, t11);
		let t14 = t4 & t13;
		{
			live = live & !t14;
		}
		let t15 = t4 & live;
		let t16 = splat(1u32);
		let t17 = x5 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = t17 & t18;
		t4 = t4 & live;
	}
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `wv_match_bound`.
pub(super) unsafe fn i723c65d529f6f8a4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	x6 = i16609a38401722cc(l, lid0, live, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t1, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = splat(3u32);
		let t5 = ceq_r(x8, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x1);
				let mut t10 = [0u32; 8];
				let mut t11 = t8;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i920e942b95977ca7(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
					t10[j] = t12;
				}
				t7 = regs2(t10);
			} else {
				t7 = i8f20f1e01d651a90(l, lid0, t6, x1);
			}
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14 = ceq_r(x8, t13);
			let t15 = live & t14;
			{
				let t16: R<2>;
				let t17 = bits(&t15);
				if t17.count_ones() <= 2 {
					let t18 = words4(x1);
					let t19 = words2(x7);
					let mut t20 = [0u32; 8];
					let mut t21 = t17;
					while t21 != 0 {
						let j = t21.trailing_zeros() as usize;
						t21 &= t21 - 1;
						let t22 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
						t20[j] = vgetq_lane_u32::<0>(t22[0]);
					}
					t16 = regs2(t20);
				} else {
					t16 = i72547d548afc46df(l, lid0, t15, x1, x7);
				}
				x10 = t16;
				let mut t23 = t15;
				loop {
					let t24 = splat(4294967295u32);
					let t25 = cne_r(x10, t24);
					t23 = t23 & t25;
					if !any(&t23) { break; }
					let t26 = x9;
					x9 = x9 - t23;
					let t27 = t23 & live;
					let t28: R<2>;
					let t29 = bits(&t27);
					if t29.count_ones() <= 2 {
						let t30 = words4(x1);
						let t31 = words2(x7);
						let t32 = words2(x10);
						let mut t33 = [0u32; 8];
						let mut t34 = t29;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], t32[j]);
							t33[j] = vgetq_lane_u32::<0>(t35[0]);
						}
						t28 = regs2(t33);
					} else {
						t28 = ib76dbaa90689c1a3(l, lid0, t27, x1, x7, x10);
					}
					x10 = t28;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_first`.
pub(super) unsafe fn i72547d548afc46df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = ib28a0df4955f9cdd(l, lid0, live, t1, t2, x1);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `wv_xprobe`.
pub(super) unsafe fn i7276ddc3f84b493f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 200]; 8] {
	let mut x12 = [[0u8; 200]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10, mut x11] = [Z2; 5];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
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
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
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
		let t19: R<2>;
		let t20 = bits(&t2);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i810d499c41928af9(l, lid0, splat(u32::MAX), t21[j], x9);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(x9);
			t19 = ia1359a0fdae0f49b(l, lid0, t2, x1, t25);
		}
		x10 = t19;
		let t26 = ix_on(t2, t3);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 88);
		let t28: R<2>;
		let t29 = bits(&t2);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x9);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = splat(x9);
			t28 = i193d88961943e24a(l, lid0, t2, t27, x2, t35);
		}
		x11 = t28;
		let t36 = splat(4294967295u32);
		let t37 = ceq_r(x11, t36);
		let t38 = t2 & !t37;
		let mut t39: R<2> = t37;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t40, 88);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x10);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t42 = regs2(t46);
			} else {
				t42 = i6fc59f1b4ef46230(l, lid0, t38, t41, x10);
			}
			let t49 = !t42;
			t39 = bsl_r(t38, t49, t39);
		}
		let t50 = t2 & t39;
		if any(&t50) {
			t18 = t18 | t50;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t51) {
			let t52 = ceq_r(x4, t0);
			let t53 = t51 & t52;
			if any(&t53) {
				x5 = bsl_r(t53, x11, x5);
				let t54 = i67ca29bc64987dfa(l, lid0, t53, x0b, x0i, x10);
				x7 = bsl_w(t53, t54, x7);
			}
			let t55 = t51 & !t52;
			if any(&t55) {
				x6 = bsl_r(t55, x11, x6);
				let t56 = i67ca29bc64987dfa(l, lid0, t55, x0b, x0i, x10);
				x8 = bsl_w(t55, t56, x8);
			}
			let t57 = x4;
			x4 = x4 - t51;
		}
		let t58 = t2 & live;
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t60 = iota(x0i);
	let t61 = ix_on(live, t60);
	let t62 = ld_u64(x0b as *const u8, t61, 88);
	let t63 = i861fa077bfc2d100(l, lid0, live, t62, x3);
	let t64 = words2(live);
	for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t65 = iota(0u32);
	let t66 = words2(t65);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t66[j] as usize * 200));
	let t67: R<2> = lo(x6);
	let t68 = shl64(cat_w(t67, Z2), 4u64 as u32);
	let t69: R<2> = lo(x5);
	let t70 = cat_w(t69, Z2) | t68;
	let t71 = words2(t65);
	stj_u64(live, t70, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t71[j] as usize * 200));
	let t72 = words2(t65);
	stj_u64(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t72[j] as usize * 200));
	let t73 = words2(t65);
	stj_u64(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t73[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wv_step`.
pub(super) unsafe fn i72803df6c5acb82f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words4(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = words2(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = words2(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x5);
				t14[j] = x5_j as u32;
				x5 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16 = clt_r(t15, x2);
		let t17 = splat(x6);
		let t18 = clt_r(t17, x4);
		let t19 = t16 & t18;
		t5 = t5 & t19;
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21 = x5 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x0 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26 = t25 * t24;
		let t27 = t20 + t26;
		let t28 = t25 * t27;
		let t29 = x5 + t28;
		x5 = bsl_r(t5, t29, x5);
		let t30 = t5 & live;
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `wv_run_bucket`.
pub(super) unsafe fn i72ca12f30403d7eb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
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
					let t86 = i85b171cc7c79603b(l, lid0, t78, x0b, x0i, t79);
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

/// `fx_own`.
pub(super) unsafe fn i733c711fdad5643c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = splat(a0);
	let t4 = ceq_r(t2, t3);
	let t5 = t1 & t4;
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		t6 = bsl_r(t8, t0, t6);
	}
	res = t6;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i73a60a5a8a73ab81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i851e628b688fdd07(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = ifa0fd9df13f4070d(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = if08e35f1cfba5c48(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = ifa0fd9df13f4070d(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i74dca5b7c086c34c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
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
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i754c24d672e30cff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ifdf5c843f5fd9d61(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `wv_head_col`.
pub(super) unsafe fn i7583385cbac86f7f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i6710d8142efa820f(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i810d499c41928af9(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat(x9);
			t9 = ia1359a0fdae0f49b(l, lid0, t7, x8, t15);
		}
		let t16 = i85b171cc7c79603b(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = bsl_w(t7, t16, res);
		live = live & !t7;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i3440cf059c1b5924(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = iddf31b00df11b380(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = regs4(t30);
		} else {
			t27 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat(x9);
			t34 = ia1359a0fdae0f49b(l, lid0, live, x8, t40);
		}
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t27);
			let t44 = words2(x7);
			let t45 = words2(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t41 = regs4(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t50[r], vdupq_n_u32(168))));
			let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t50[r], vdupq_n_u32(168))));
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i93e420f144ec6cbe(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = bsl_w(live, t41, res);
		live = live & !live;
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

/// `wv_end_rel`.
pub(super) unsafe fn i76649c5a99dbdd2d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = ic9e63fa5ddec24e2(l, lid0, live, x0, x5);
	let t2: R<2>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = ice037572c33bfb1c(l, lid0, live, x0, x5, x4);
		let t4 = i363b06b5ed58c25c(l, lid0, live, x0, t3);
		t2 = i2b9699e1792e407b(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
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

