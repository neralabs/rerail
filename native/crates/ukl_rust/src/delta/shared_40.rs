//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_filter_write_inner`.
pub(super) unsafe fn icf4e3f9d13095853(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z2; 8];
	let mut x18 = Z4;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(5u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ib23290c7d4749a89(l, lid0, live, x11, t19, x12, x10, x14, 5u32);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x15, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ibd9704073a446717(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i2a08ea803d496044(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z4;
				let t28 = live & x17;
				let t29 = live & !x17;
				if any(&t28) {
					let t30: R<4>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = regs4(t32);
					} else {
						let t36 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = bsl_w(t28, t30, t27);
				}
				if any(&t29) {
					let t37: R<4>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = regs4(t39);
					} else {
						let t43 = if760e5411abc21d8(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = bsl_w(t29, t37, t27);
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = x13 & t45;
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i6cfb57e8459ffbe5(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i3e60f39e3c1e31bd(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = x19 + x21;
				let mut t54 = live;
				loop {
					let t55 = x19 + x20;
					let t56 = clt_r(x22, t55);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = words4(x18);
						let t59 = words2(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t54, x18, x22);
					}
					let t61 = t54 & live;
					let t62 = splat(1u32);
					let t63 = x22 + t62;
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66 = !x17;
				let t67: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[r])));
				let t68 = Z2;
				let t69 = cne_r(x21, t68);
				let t70 = t67 & t69;
				let t71 = live & t70;
				{
					let t72: R<4>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = regs4(t74);
					} else {
						let t78 = if760e5411abc21d8(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80 = !x17;
				let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[r])));
				let t82 = cne_r(x21, t68);
				let t83 = t81 & t82;
				let t84 = live & t83;
				let mut t85: R<2> = t83;
				if any(&t84) {
					let t86: R<2>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = words2(x15);
						let mut t89 = [0u32; 8];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i14e1b1f88298d9e3(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = regs2(t89);
					} else {
						t86 = i086fb20c1506afcf(l, lid0, t84, x11, x15);
					}
					t85 = bsl_r(t84, t86, t85);
				}
				let t92 = live & t85;
				{
					let t93: R<4>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[8 + j] = (t98 >> 32) as u32;
						}
						t93 = regs4(t95);
					} else {
						let t99 = if760e5411abc21d8(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t92, t93, 376u32, x21);
				}
				let t100 = !x17;
				let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[r])));
				let mut t102 = Z2;
				let t103 = live & t101;
				let t104 = live & !t101;
				if any(&t103) {
					let t105: R<4>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 16];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[8 + j] = (t110 >> 32) as u32;
						}
						t105 = regs4(t107);
					} else {
						let t111 = if760e5411abc21d8(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = i42119ba7ec5c2466(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = bsl_r(t103, t112, t102);
				}
				{
					t102 = bsl_r(t104, t68, t102);
				}
				x23 = t102;
				let t113 = cne_r(x23, t68);
				let t114 = live & t113;
				{
					let t115: R<4>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 16];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[8 + j] = (t120 >> 32) as u32;
						}
						t115 = regs4(t117);
					} else {
						let t121 = if760e5411abc21d8(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `rr_counted`.
pub(super) unsafe fn icf5ae1853fb32bec(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = idc2c4b0097924e72(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i1b7400bd36db0219(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn icf7fba870d0e9c63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1f97cc149e811899(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i1f97cc149e811899(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `semi_group`.
pub(super) unsafe fn icf8f45dfce345374(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z2; 25];
	let [mut x26, mut x42] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = i53473e6930dfeb65(l, lid0, splat(u32::MAX), arg2);
	let t1 = ie0aca342e0e9e438(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i08007d7c799f00d3(l, lid0, arg0, t0.as_ptr());
	let t6 = i08007d7c799f00d3(l, lid0, arg0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z2;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17 = clt_r(t15, t16);
		if !all(&t17) { break; }
		x24 = i7d476da480362683(l, lid0, splat(u32::MAX), arg0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x24, t18);
		let mut t20: R<2> = t19;
		if any(&t19) {
			let t21 = i8bb3e67afc7b08b7(l, lid0, t19, arg0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23 = cne_r(t21, t22);
			t20 = bsl_r(t19, t23, t20);
		}
		let mut t24 = Z2;
		let t25 = !t20;
		{
			let t26 = splat(1u32);
			t24 = bsl_r(t20, t26, t24);
		}
		{
			t24 = bsl_r(t25, t14, t24);
		}
		x20 = x20 + t24;
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30 = clt_r(t28, t29);
		t27 = t27 & t30;
		if !any(&t27) { break; }
		x24 = i7d476da480362683(l, lid0, t27, arg0, t5.as_ptr(), t28);
		let t31 = splat(4294967295u32);
		let t32 = cne_r(x24, t31);
		let t33 = t27 & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = i8bb3e67afc7b08b7(l, lid0, t33, arg0, arg2, x2, x24, &mut x23);
			let t36 = splat(0i32 as u32);
			let t37 = cne_r(t35, t36);
			t34 = bsl_r(t33, t37, t34);
		}
		let mut t38 = Z2;
		let t39 = t27 & t34;
		let t40 = t27 & !t34;
		{
			let t41 = splat(1u32);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, t14, t38);
		}
		let t42 = x20 + t38;
		x20 = bsl_r(t27, t42, x20);
		let t43 = t27 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t44 = iota(x6);
	x25 = t44;
	let mut t45 = live;
	loop {
		let t46 = splat(x17);
		let t47 = clt_r(x25, t46);
		t45 = t45 & t47;
		if !any(&t45) { break; }
		let mut t48 = Z2;
		let t49 = t6.as_ptr();
		let t50 = t1.as_ptr();
		let t51 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i1e009022fe9708d2(l, lid0, t45, arg0, t49, t50, t51, x25, &mut x26);
		let t52 = splat(0i32 as u32);
		let t53 = ceq_r(x27, t52);
		let t54 = t45 & t53;
		if any(&t54) {
			t48 = t48 | t54;
		}
		let t55: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t45[r], live[r]), t48[r])));
		if any(&t55) {
			let t56: u32;
			if x13 {
				t56 = 1u32;
			} else {
				t56 = 0u32;
			}
			let t57 = splat(t56);
			let t58 = x21 + t57;
			x21 = bsl_r(t55, t58, x21);
			if x18 {
				let t59 = idf059cfb34619f0b(l, lid0, t55, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t52, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t60 = x20 + t59;
				x20 = bsl_r(t55, t60, x20);
			}
		}
		let t61 = t45 & live;
		let t62 = splat(x7);
		let t63 = x25 + t62;
		x25 = bsl_r(t61, t63, x25);
	}
	let t64 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t64);
	let t65 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t65);
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t66 = ceq_r(t44, t14);
		let t67 = live & t66;
		{
			let t68: R<2>;
			if x12 {
				let t69 = splat64(x3 as usize as u64);
				t68 = ifdd8b38b53c3bef1(l, lid0, t67, t69, x20);
			} else {
				t68 = splat(4294967295u32);
			}
			let t70 = bits(&t67);
			if t70 != 0 {
			    let j = 31 - t70.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t68)[j]);
			}
			let t71: R<2>;
			if x13 {
				let t72 = splat64(x5 as usize as u64);
				t71 = ifdd8b38b53c3bef1(l, lid0, t67, t72, x21);
			} else {
				t71 = splat(4294967295u32);
			}
			let t73 = bits(&t67);
			if t73 != 0 {
			    let j = 31 - t73.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t71)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t74 = splat(4294967295u32);
		x35 = t74;
		let t75 = iota(x34);
		let t76 = splat(x16);
		let t77 = clt_r(t75, t76);
		let mut t78 = Z2;
		let t79 = !t77;
		if any(&t77) {
			let t80 = i7d476da480362683(l, lid0, t77, arg0, t5.as_ptr(), t75);
			t78 = bsl_r(t77, t80, t78);
		}
		{
			t78 = bsl_r(t79, t74, t78);
		}
		x36 = t78;
		let t81 = cne_r(x36, t74);
		let mut t82 = Z2;
		let t83 = !t81;
		if any(&t81) {
			let t84 = i8bb3e67afc7b08b7(l, lid0, t81, arg0, arg2, x2, x36, &mut x35);
			t82 = bsl_r(t81, t84, t82);
		}
		{
			let t85 = splat(0i32 as u32);
			t82 = bsl_r(t83, t85, t82);
		}
		x37 = t82;
		let t86 = splat(0i32 as u32);
		let t87 = cne_r(x37, t86);
		let mut t88 = Z2;
		let t89 = !t87;
		{
			let t90 = splat(1u32);
			t88 = bsl_r(t87, t90, t88);
		}
		{
			t88 = bsl_r(t89, t14, t88);
		}
		let t91 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t88, x6, x7, arg8);
		let t92 = iota(0u32);
		x38_0 = ld_u32((t91.as_ptr() as *const u8) as *const u8, t92, 8);
		x38_4 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t93 = cne_r(x37, t86);
		let t94 = splat(x19);
		let t95 = ceq_r(x37, t94);
		let t96 = t93 & t95;
		let mut t97 = Z2;
		let t98 = !t96;
		{
			let t99 = splat(1u32);
			t97 = bsl_r(t96, t99, t97);
		}
		{
			t97 = bsl_r(t98, t14, t97);
		}
		let t100 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t97, x6, x7, arg8);
		x39_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t92, 8);
		x39_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t101 = cne_r(x37, t86);
		let t102 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t103 = t101 & t102;
		if any(&t103) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t104 = splat(x28);
				let t105 = t104 + x30;
				let t106 = t105 + x38_0;
				let t107 = splat64(arg0 as usize as u64);
				let t108 = splat(x40);
				let t109 = i6fd4fd02b9903dc0(l, lid0, t103, t107, x35, x36, t108);
				let t110 = bits(&t103);
				if t110.count_ones() <= 2 {
					let t111 = words2(t106);
					let t112 = words4(t109);
					let mut t113 = t110;
					while t113 != 0 {
						let j = t113.trailing_zeros() as usize;
						t113 &= t113 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t111[j], x40, ((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64);
					}
				} else {
					let t114 = splat64(x3 as usize as u64);
					let t115 = splat(x40);
					i82f47eb9807485e2(l, lid0, t103, t114, t106, t115, t109);
				}
				let t116 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t117 = splat(x28);
			let t118 = t117 + x30;
			let t119 = t118 + x38_0;
			let t120 = splat64(x3 as usize as u64);
			ic32ca02fe5bc3792(l, lid0, t103, t120, t119, x37);
		}
		let t121 = cne_r(x37, t86);
		let t122 = splat(x19);
		let t123 = ceq_r(x37, t122);
		let t124 = t121 & t123;
		if any(&t124) {
			let t125 = x31 + x39_0;
			let t126 = splat64(arg0 as usize as u64);
			let t127 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t128 = i6fd4fd02b9903dc0(l, lid0, t124, t126, x35, x36, t127);
			let t129 = bits(&t124);
			if t129.count_ones() <= 2 {
				let t130 = words2(t125);
				let t131 = words4(t128);
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x4, t130[j], ((t131[8 + j] as u64) << 32 | t131[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, t124, x4, t125, t128);
			}
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t133 = iota(x6.wrapping_add(x41));
		let t134 = splat(u32::MAX);
		let t135 = t6.as_ptr();
		let t136 = t1.as_ptr();
		let t137 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i1e009022fe9708d2(l, lid0, t134, arg0, t135, t136, t137, t133, &mut x42);
		let t138 = splat(1i32 as u32);
		let t139 = ceq_r(x43, t138);
		let t140: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t139[r])));
		let t141 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t142 = cne_r(t140, t141);
		let mut t143 = Z2;
		let t144 = !t142;
		{
			t143 = bsl_r(t142, t138, t143);
		}
		{
			let t145 = splat((-1i32) as u32);
			t143 = bsl_r(t144, t145, t143);
		}
		x44 = t143;
		let t146 = splat(0i32 as u32);
		let t147 = cne_r(x43, t146);
		let t148: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t147[r])));
		let mut t149 = Z2;
		let t150 = !t148;
		if any(&t148) {
			let t151 = ife617ff503668fa5(l, lid0, t148, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t149 = bsl_r(t148, t151, t149);
		}
		{
			t149 = bsl_r(t150, t14, t149);
		}
		x45 = t149;
		let t152 = cne_r(x43, t146);
		let t153: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t152[r])));
		let mut t154 = Z2;
		let t155 = !t153;
		{
			let t156 = splat(1u32);
			t154 = bsl_r(t153, t156, t154);
		}
		{
			t154 = bsl_r(t155, t14, t154);
		}
		let t157 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t154, x6, x7, arg8);
		let t158 = iota(0u32);
		x46_0 = ld_u32((t157.as_ptr() as *const u8) as *const u8, t158, 8);
		x46_4 = ld_u32((t157.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t159 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t159.as_ptr() as *const u8) as *const u8, t158, 8);
		x47_4 = ld_u32((t159.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t160 = splat(x19);
		let t161 = ceq_r(x44, t160);
		let mut t162 = Z2;
		let t163 = !t161;
		{
			t162 = bsl_r(t161, x45, t162);
		}
		{
			t162 = bsl_r(t163, t14, t162);
		}
		let t164 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t162, x6, x7, arg8);
		x48_0 = ld_u32((t164.as_ptr() as *const u8) as *const u8, t158, 8);
		x48_4 = ld_u32((t164.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t165 = cne_r(x43, t146);
		let t166: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t165[r])));
		let t167 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t168 = t166 & t167;
		{
			let t169 = splat(x29);
			let t170 = t169 + x32;
			let t171 = t170 + x46_0;
			let t172 = bits(&t168);
			if t172.count_ones() <= 2 {
				let t173 = words2(t171);
				let t174 = words4(x42);
				let mut t175 = t172;
				while t175 != 0 {
					let j = t175.trailing_zeros() as usize;
					t175 &= t175 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t173[j], 0u32, ((t174[8 + j] as u64) << 32 | t174[j] as u64) as i64);
				}
			} else {
				let t176 = splat64(x5 as usize as u64);
				i82f47eb9807485e2(l, lid0, t168, t176, t171, t14, x42);
			}
			let t177 = splat(x29);
			let t178 = t177 + x32;
			let t179 = t178 + x46_0;
			let t180 = splat64(x5 as usize as u64);
			ic32ca02fe5bc3792(l, lid0, t168, t180, t179, x43);
		}
		let t181 = cne_r(x45, t14);
		if any(&t181) {
			let t182: *const u8;
			if ((x28) != (4294967295u32)) {
				t182 = x3;
			} else {
				t182 = 0u64 as u64 as usize as *const u8;
			}
			let t183 = splat(x28);
			let t184 = t183 + x30;
			let t185 = t184 + x47_0;
			let t186 = x31 + x48_0;
			let t187 = ife617ff503668fa5(l, lid0, t181, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t182, t185, x4, t186, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t188 = i13a7d9a8602fd819(l, lid0, x4, x31, x6, x7, arg8);
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn icfb064eb423a1332(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `probe_next`.
pub(super) unsafe fn icfbd3f372b596359(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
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
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = t3 & t5;
			if !any(&t3) { break; }
			let mut t6 = Z2;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = t7 + x1;
			let t8 = splat(4u32);
			let t9 = t8 * x1;
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = i0bf7bf38402a93be(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17 = cne_r(t15, t16);
			let t18 = t3 & !t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = i145fa368077975ce(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = bsl_r(t18, t21, t19);
			}
			let t22 = t3 & t19;
			if any(&t22) {
				t6 = t6 | t22;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = i11121458618118e4(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28 = t23 & t27;
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i665256d72dba2bc5(l, lid0, t28, t29, 1u32);
					res = bsl_r(t28, x2, res);
					live = live & !t28;
				}
				let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t23[r], live[r]), t6[r])));
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					ibb0a623198241905(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = t33 & t34;
				if !any(&t33) { break; }
				let mut t35 = Z2;
				let t36: R<2>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<2>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 8];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = regs2(t39);
					} else {
						let t42 = i78caf5aac05a73b4(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<2>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<2>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 8];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = regs2(t46);
						} else {
							let t49 = i7edaf2175777dc02(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<2>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<4>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 16];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[8 + j] = (t57 >> 32) as u32;
								}
								t51 = regs4(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i858d8ff0e83197a8(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<2> = lo(t51);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = t61 + t60;
						} else {
							t50 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t43 = t50;
					}
					t36 = t43;
				}
				x3 = t36;
				let t62 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t33) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t63 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t64 = clt_r(x3, t63);
				let t65 = t33 & !t64;
				let mut t66: R<2> = t64;
				if any(&t65) {
					let t67 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
					let t68 = cge_r(x3, t67);
					t66 = bsl_r(t65, t68, t66);
				}
				let t69 = t33 & t66;
				if any(&t69) {
					t35 = t35 | t69;
				}
				let t70: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t35[r])));
				if any(&t70) {
					let mut t71 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t72 = splat64(x0 as usize as u64);
						let t73 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t74 = i0bf7bf38402a93be(l, lid0, t70, t72, x0.wrapping_add(16usize), x3, t73);
						let t75 = splat(0i32 as u32);
						t71 = cne_r(t74, t75);
					}
					let t76 = t70 & t71;
					if any(&t76) {
						if any(&t76) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = t35 | t76;
					}
					let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t35[r])));
					if any(&t77) {
						let t78 = splat64(x0 as usize as u64);
						let t79 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t80 = i0bf7bf38402a93be(l, lid0, t77, t78, x0.wrapping_add(16usize), x3, t79);
						let t81 = splat(0i32 as u32);
						let t82 = cne_r(t80, t81);
						let t83 = t77 & !t82;
						let mut t84: R<2> = t82;
						if any(&t83) {
							let t85 = splat64(x0 as usize as u64);
							let t86 = i145fa368077975ce(l, lid0, t83, t85, x0.wrapping_add(16usize), x3);
							t84 = bsl_r(t83, t86, t84);
						}
						let t87 = t77 & t84;
						if any(&t87) {
							let t88: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							i665256d72dba2bc5(l, lid0, t87, t88, 1u32);
							t35 = t35 | t87;
						}
						let t89: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t35[r])));
						if any(&t89) {
							let t90 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t91 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t92 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t93 = i11121458618118e4(l, lid0, t89, t90, t91, t92, x0.wrapping_add(16usize), x3);
							let t94 = t89 & t93;
							if any(&t94) {
								let t95: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i665256d72dba2bc5(l, lid0, t94, t95, 1u32);
								res = bsl_r(t94, x3, res);
								live = live & !t94;
							}
							let t96: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t89[r], live[r]), t35[r])));
							if any(&t96) {
								let t97: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								ibb0a623198241905(l, lid0, t96, t97, 1u32);
							}
						}
					}
				}
				t33 = t33 & live;
			}
			let t98: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t2[r])));
			if any(&t98) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t99 = splat(4294967295u32);
					res = bsl_r(t98, t99, res);
					live = live & !t98;
				}
				let t100: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t98[r], live[r]), t2[r])));
				if any(&t100) {
					i8a2c0e47c5080947(l, lid0, t100, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t101 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `consolidate_encruns_inner`.
pub(super) unsafe fn icfbec7bbdcb96960(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		ie774ef57f3f55092(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ord_place_pass`.
pub(super) unsafe fn icfd54ded0cd01f50(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ice860f928a9372d0(l, lid0, live, x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ide0d4114c2118a8c(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `wave_head_count_items_n`.
#[inline]
pub(super) unsafe fn id00edba513386468(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_list`.
#[inline]
pub(super) unsafe fn id0261111f972eda2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `anti_rows_header_items_inner`.
pub(super) unsafe fn id04ead998ed0a663(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eaebd08e07f1f6f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eaebd08e07f1f6f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_scan_items_inner`.
pub(super) unsafe fn id050ae29daf7b891(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9e68a010a06d1685(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9e68a010a06d1685(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_kind`.
pub(super) unsafe fn id06cf0b47b578b64(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = if325b24a298b10d1(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(4u32);
	res = i6fd4fd02b9903dc0(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn id08793eb1f8b5ee0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z2; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z2);
	let t2 = splat(63u32);
	let t3 = x8 & t2;
	let t4: R<2> = lo(t3);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i0cfeab65699c236e(l, lid0, live, x11);
	x13 = t2 - x12;
	x14 = 1u64;
	let t5 = x13 & t2;
	let t6: R<2> = lo(t5);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7 = x8 & t2;
	let t8: R<2> = lo(t7);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = x8 + x13;
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = x19 + t9;
	let t10 = x20 & t2;
	let t11: R<2> = lo(t10);
	let t12 = shrv64(x18, t11);
	x21 = lo(t12);
	let t13: R<2>;
	if ((2u32) < (32u32)) {
		t13 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((2u32 & 31) as i32))));
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = x22 + x21;
	let t14 = x20 & t2;
	let t15 = splat(32u32);
	let t16 = clt_r(t14, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(31u32);
		let t21 = x20 & t20;
		let t22 = splat(x14 as u32);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(t22[r], vreinterpretq_s32_u32(vandq_u32(t21[r], vdupq_n_u32(31))))));
		t17 = bsl_r(t18, t23, t17);
	}
	{
		t17 = bsl_r(t19, t0, t17);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = x24 + t24;
	let t25: R<2> = lo(x18);
	x26 = t25 & x25;
	let t26: R<2>;
	if ((3u32) < (32u32)) {
		t26 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((3u32 & 31) as i32))));
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = x4 + x27;
	let t27 = splat(8u32);
	let t28 = x28 + t27;
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = x4 + x29;
	x31 = x7;
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn id0a9b459a338ba53(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `merge_enckeys_items_n`.
pub(super) unsafe fn id0b6469bcced0963(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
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

/// `consolidate_encwords_items_inner`.
pub(super) unsafe fn id0d59c27dd792088(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i123c91d7d355733f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i123c91d7d355733f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_len`.
pub(super) unsafe fn id0f7700759e2e227(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iab27b13fd62717fc(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `text_it`.
pub(super) unsafe fn id15983561bf598a5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 24);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 24);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 24);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 24);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 24);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 24);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `merge_encruns_items_n`.
pub(super) unsafe fn id1724fbced14a698(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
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
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn id1811580928231a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia9308fac009e553a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia9308fac009e553a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn id1dbede974a4d20d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 32], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ibb1722895254ae4c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn id20d0ad1d9921f66(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 296]; 8];
	let mut x19 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z2; 3];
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = icc9c3bec64f30786(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i6416d751ff0676a5(l, lid0, live, x16);
		let t12 = words2(live);
		for j in 0..8 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t14 = Z2;
		let t15 = iota(0u32);
		let t16 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 152));
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t18 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t18[j] as usize * 152));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t20 = splat64(0u64);
		let t21 = words2(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t21[j] as usize * 152));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words2(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t23[j] as usize * 152));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words2(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t25[j] as usize * 152));
		x20 = 0u32;
		loop {
			if !(x20 < 9u32) { break; }
			let t26 = i3f296b648cb85c21(l, lid0, live, x18);
			let t27: R<2>;
			if (9u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (9u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))));
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words2(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 152));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words2(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 152));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = i8eef54675cd40dd6(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn id24ad362ddeee67f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = ie75edc22f2c4ec81(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn id24ae86ab81fe725(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, mut x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if ((x3) < ((x2).wrapping_add(2u32))) {
		res = 1i32 != 0;
		return res;
	}
	x3 = x3.wrapping_sub(x2.wrapping_add(2u32));
	let t0 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, x3.checked_div(2u32).unwrap_or(0));
	x4 = (x1.wrapping_add(((t0 as u32).wrapping_add(4u32.wrapping_mul(x3.checked_rem(2u32).unwrap_or(0))) as u64) as usize) as *const u32).read_unaligned();
	let t1: i32;
	if (((x3).checked_rem(2u32).unwrap_or(0)) == (1u32)) {
		t1 = (x4 == 4294967295u32) as i32;
	} else {
		let mut t2: bool = x4 == 4294967295u32;
		if !t2 {
			t2 = x4 == 4294967294u32;
		}
		t1 = t2 as i32;
	}
	res = t1 != 0;
	return res;
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn id27ebf0e7ff51748(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `k_arity`.
pub(super) unsafe fn id282c01f3a4089c4(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1 = [0u8; 36];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 36); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(6u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn id28a25d9c3a2b2b2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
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
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z2; 11];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = if8e58b7d7ca0a856(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22 = clt_r(t20, t21);
		let mut t23: R<2> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = idccc724c4e36fe89(l, lid0, t22, t24, t25, t20);
			t23 = bsl_r(t22, t26, t23);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = i8e48d5d413d6e15f(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t28, x25);
		}
		let t29 = splat(1u32);
		let t30 = x25 & t29;
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t32 = t31 & t29;
		let t33 = t30 + t32;
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t35 = t34 & t29;
		x27 = t33 + t35;
		let t36 = splat(3u32);
		let t37 = x25 & t36;
		let t38 = cne_r(t37, t36);
		x28 = x26 & t38;
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z2;
		let t41 = !x28;
		{
			t40 = bsl_r(x28, t29, t40);
		}
		{
			t40 = bsl_r(t41, t15, t40);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t44 = t43 & t29;
			let t45 = cne_r(t44, t15);
			if any(&t45) {
				let t46 = x19 + x29_0;
				let t47 = x32;
				x32 = x32 - t45;
				let t48 = t46 + t47;
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = words2(t48);
					let t53 = words2(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z2);
					i4ffaa5eee5fc2c74(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57 = x20 + x30_0;
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = i6fd4fd02b9903dc0(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = words2(t57);
				let t64 = words4(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t66 = i13a7d9a8602fd819(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i13a7d9a8602fd819(l, lid0, x17, x20, x9, x10, arg8);
}

/// `src_item`.
pub(super) unsafe fn id297d311c1e8d014(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = ic82fd22c545d7b01(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = t7 & !t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24 = ix_on(t22, t0);
			let t25 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t24, 312);
			let t26 = splat(x5.wrapping_add(1u32));
			let t27 = ceq_r(t26, t25);
			t23 = bsl_r(t22, t27, t23);
		}
		let t28 = t7 & t23;
		if any(&t28) {
			let t29 = cge_r(x1, x6);
			(*x3) = bsl_r(t28, t29, *x3);
			let mut t30 = Z2;
			let t31 = t28 & (*x3);
			let t32 = t28 & !(*x3);
			if any(&t31) {
				let t33 = ix_on(t31, t9);
				let t34 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t31, t9);
				let t36 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 80);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t36);
					let mut t40 = [0u32; 8];
					let mut t41 = t38;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8);
						t40[j] = t42;
					}
					t37 = regs2(t40);
				} else {
					t37 = ied1a1717c6a5b3c8(l, lid0, t31, t36);
				}
				let t43 = t37 + x1;
				let t44 = t43 - x6;
				let t45: R<4>;
				let t46 = bits(&t31);
				if t46.count_ones() <= 2 {
					let t47 = words4(t34);
					let t48 = words2(t44);
					let mut t49 = [0u32; 16];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j], 1u32);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
						t49[8 + j] = vgetq_lane_u32::<0>(t51[2]);
					}
					t45 = regs4(t49);
				} else {
					let t52 = splat(1u32);
					t45 = iafb2cfadabd7f763(l, lid0, t31, t34, t44, t52);
				}
				let t53: R<2> = lo(t45);
				t30 = bsl_r(t31, t53, t30);
			}
			if any(&t32) {
				let t54 = ix_on(t32, t9);
				let t55 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t54, 80);
				let t56 = t55 + x1;
				t30 = bsl_r(t32, t56, t30);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t28, t30, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t57 = words2(t28);
			for j in 0..8 { if t57[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t28;
		}
		let t58 = t7 & live;
		if any(&t58) {
			let t59 = x6 + x7;
			x1 = x1 - t59;
			let t60 = ix_on(t58, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 312);
			let t62 = ix_on(t58, t9);
			let t63 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t62, 80);
			let t64 = ic82fd22c545d7b01(l, lid0, t58, t61, t63);
			let t65 = words2(t58);
			for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t66 = t7 & live;
		let t67 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `chains_count_items_n`.
#[inline]
pub(super) unsafe fn id298b33f7019bc12(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i96dd00cb5a01aa24(l, lid0, live, arg0, x2);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn id2a254000957c756(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i62155d9512bf46fa(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = ice037572c33bfb1c(l, lid0, live, a2, x1, t2);
	let t3 = if0a5a4c89b79c623(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = i6e4935fbf878fea9(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i363b06b5ed58c25c(l, lid0, live, a2, x2);
	x3 = i2b9699e1792e407b(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, t6, t8);
	}
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words2(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = i2d64cac5f5fe05c4(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = bsl_r(t10, t11, t8);
	}
	x4 = t8;
	let t18 = cne_r(x4, t6);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22 = t21 + x4;
		let t23: R<2>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = regs2(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i8012ae76150c141c(l, lid0, t19, t29, t22);
		}
		t20 = bsl_r(t19, t23, t20);
	}
	res = t20;
	return res;
}

/// `wave_head_size_items_inner`.
pub(super) unsafe fn id2ac22a8a2c9ecf9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2235be93eb46b82f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2235be93eb46b82f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_atomic_store`.
#[inline]
pub(super) unsafe fn id2b74a05461dc3bb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0 as *mut u32).write_unaligned(x1);
}

/// `state_count`.
pub(super) unsafe fn id2cce97ea4b626d5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ic82fd22c545d7b01(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t7[r])));
		let t9 = t0 & t8;
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i95b7b1a4dba09098(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12 = t9 & t11;
			let mut t13: R<2> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = ie99917931920e144(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = bsl_r(t12, t16, t13);
			}
			res = bsl_r(t9, t13, res);
			live = live & !t9;
		}
		let t17 = t0 & live;
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `wv_doc`.
pub(super) unsafe fn id31ae073052d1cae(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: *const u8) -> [u8; 176] {
	let mut x5 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = ie202a0027e2fa3ee(l, lid0, live, t10, t9);
	let t12 = t0 * x2;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x2;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = ie202a0027e2fa3ee(l, lid0, live, t27, t26);
	let t29 = t0 * x2;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x2;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x2;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = ie202a0027e2fa3ee(l, lid0, live, t51, t50);
	let t53 = i238a7e931521c78f(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	if any(&live) { core::ptr::copy(t53.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(x4);
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `layer_get`.
pub(super) unsafe fn id32b86ce211559fa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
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
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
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
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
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
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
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

/// `ukl_sg_shuffle`.
pub(super) unsafe fn id32fa7f0a36c2bff(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words2(x0);
	let t4 = words2(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs2(t5);
	return res;
}

/// `rl_head`.
pub(super) unsafe fn id36ce466eb85d1b0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	if t0 {
		res = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 3u32);
		return res;
	}
	if ((x2) == (1u32)) {
		res = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 2u32);
		return res;
	}
	let t1: u32;
	if ((x3) > (0i32)) {
		t1 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 3u32);
	} else {
		t1 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 2u32);
	}
	res = t1;
	return res;
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn id3920262b53e903a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

