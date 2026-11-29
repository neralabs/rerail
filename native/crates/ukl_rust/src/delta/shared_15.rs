//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `room_of_room_of_inner`.
pub(super) unsafe fn ie82adcc727c541bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<16>; 8] = [Z16; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [Z8; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [Z16; 6];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = splat(u32::MAX);
	let t19 = n32(t18, 0);
	let t20 = if any_n(&t19) { ifa34a76351e5b729(l, lid0, t19, n64(t16, 0), n32(t17, 0)) } else { Z4 };
	let t21 = n32(t18, 1);
	let t22 = if any_n(&t21) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t21, n64(t16, 1), n32(t17, 1)) } else { Z4 };
	let t23 = n32(t18, 2);
	let t24 = if any_n(&t23) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t23, n64(t16, 2), n32(t17, 2)) } else { Z4 };
	let t25 = n32(t18, 3);
	let t26 = if any_n(&t25) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t25, n64(t16, 3), n32(t17, 3)) } else { Z4 };
	x15 = j64([t20, t22, t24, t26]);
	let t27 = addrs_w(x15, splat(u32::MAX));
	let t28 = splat64(arg0 as usize as u64);
	let t29 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t30 = splat(u32::MAX);
	let t31 = n32(t30, 0);
	let t32 = if any_n(&t31) { ifa34a76351e5b729(l, lid0, t31, n64(t28, 0), n32(t29, 0)) } else { Z4 };
	let t33 = n32(t30, 1);
	let t34 = if any_n(&t33) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t33, n64(t28, 1), n32(t29, 1)) } else { Z4 };
	let t35 = n32(t30, 2);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t35, n64(t28, 2), n32(t29, 2)) } else { Z4 };
	let t37 = n32(t30, 3);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t37, n64(t28, 3), n32(t29, 3)) } else { Z4 };
	x16 = j64([t32, t34, t36, t38]);
	let t39 = addrs_w(x16, splat(u32::MAX));
	let t40 = splat64(arg0 as usize as u64);
	let t41 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t42 = splat(u32::MAX);
	let t43 = n32(t42, 0);
	let t44 = if any_n(&t43) { ifa34a76351e5b729(l, lid0, t43, n64(t40, 0), n32(t41, 0)) } else { Z4 };
	let t45 = n32(t42, 1);
	let t46 = if any_n(&t45) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t45, n64(t40, 1), n32(t41, 1)) } else { Z4 };
	let t47 = n32(t42, 2);
	let t48 = if any_n(&t47) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t47, n64(t40, 2), n32(t41, 2)) } else { Z4 };
	let t49 = n32(t42, 3);
	let t50 = if any_n(&t49) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t49, n64(t40, 3), n32(t41, 3)) } else { Z4 };
	x17 = j64([t44, t46, t48, t50]);
	let t51 = addrs_w(x17, splat(u32::MAX));
	let t52 = splat64(arg0 as usize as u64);
	let t53 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54 = splat(u32::MAX);
	let t55 = n32(t54, 0);
	let t56 = if any_n(&t55) { ifa34a76351e5b729(l, lid0, t55, n64(t52, 0), n32(t53, 0)) } else { Z4 };
	let t57 = n32(t54, 1);
	let t58 = if any_n(&t57) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t57, n64(t52, 1), n32(t53, 1)) } else { Z4 };
	let t59 = n32(t54, 2);
	let t60 = if any_n(&t59) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t59, n64(t52, 2), n32(t53, 2)) } else { Z4 };
	let t61 = n32(t54, 3);
	let t62 = if any_n(&t61) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t61, n64(t52, 3), n32(t53, 3)) } else { Z4 };
	x18 = j64([t56, t58, t60, t62]);
	let t63 = addrs_w(x18, splat(u32::MAX));
	let t64 = splat64(0u64);
	x20 = t64;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t65 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t65] = t64;
		let t66 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = ied47ec8e8577e8b9(l, lid0, splat(u32::MAX), x16);
	x23 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t67 = live;
	loop {
		let t68 = iota(x24);
		let t69 = clt_r(t68, x22);
		t67 = t67 & t69;
		if !any(&t67) { break; }
		let t70 = n32(t67, 0);
		let t71 = if any_n(&t70) { i3d52d7b9f6db0196(l, lid0, t70, n64(x16, 0), n32(t68, 0)) } else { Z4 };
		let t72 = n32(t67, 1);
		let t73 = if any_n(&t72) { i3d52d7b9f6db0196(l, lid0.wrapping_add(8u32), t72, n64(x16, 1), n32(t68, 1)) } else { Z4 };
		let t74 = n32(t67, 2);
		let t75 = if any_n(&t74) { i3d52d7b9f6db0196(l, lid0.wrapping_add(16u32), t74, n64(x16, 2), n32(t68, 2)) } else { Z4 };
		let t76 = n32(t67, 3);
		let t77 = if any_n(&t76) { i3d52d7b9f6db0196(l, lid0.wrapping_add(24u32), t76, n64(x16, 3), n32(t68, 3)) } else { Z4 };
		let t78 = j64([t71, t73, t75, t77]);
		let t79: R<8> = lo(t78);
		i7098ee08ff76caef(l, lid0, t67, x15, t79, &mut x19);
		let t80 = t67 & live;
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t81 = live;
	loop {
		let t82 = iota(x25);
		let t83 = clt_r(t82, x23);
		t81 = t81 & t83;
		if !any(&t81) { break; }
		let t84 = n32(t81, 0);
		let t85 = if any_n(&t84) { i364e2885827d9ea9(l, lid0, t84, arg0, n64(x17, 0), n32(t82, 0)) } else { Z2 };
		let t86 = n32(t81, 1);
		let t87 = if any_n(&t86) { i364e2885827d9ea9(l, lid0.wrapping_add(8u32), t86, arg0, n64(x17, 1), n32(t82, 1)) } else { Z2 };
		let t88 = n32(t81, 2);
		let t89 = if any_n(&t88) { i364e2885827d9ea9(l, lid0.wrapping_add(16u32), t88, arg0, n64(x17, 2), n32(t82, 2)) } else { Z2 };
		let t90 = n32(t81, 3);
		let t91 = if any_n(&t90) { i364e2885827d9ea9(l, lid0.wrapping_add(24u32), t90, arg0, n64(x17, 3), n32(t82, 3)) } else { Z2 };
		let t92 = j32([t85, t87, t89, t91]);
		let t93: R<8> = lo(t92);
		let t94 = x20 + cat_w(t93, Z8);
		x20 = bsl_w(t81, t94, x20);
		let t95 = t81 & live;
		x25 = x25.wrapping_add(x10);
	}
	x20 = i047d636c8588242a(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t96 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i047d636c8588242a(l, lid0, 0u32, x19[t96], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			let t97 = iota(x9);
			let t98 = ceq_r(t97, t0);
			let t99 = live & t98;
			{
				let t100 = x27 + x20;
				let t101 = x18 + splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64);
				let t102: [usize; 32] = core::array::from_fn(|j| t63[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t101, t99, t100);
			}
		}
		let t103 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `ord_a1`.
pub(super) unsafe fn ie8a7870e3dd61141(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i378756935f602115(l, lid0, live, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any_n(&t8) {
		let t10 = ix_on_n(t8, t0);
		let t11 = ld_u32_n(x0b.wrapping_add(116u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any_n(&t9) {
		let t12 = ix_on_n(t9, t0);
		let t13 = ld_u32_n(x0b.wrapping_add(104u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `item_digest`.
pub(super) unsafe fn ie98f606f4d52c125(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<16> {
	let mut x3: u32 = 0;
	let mut x4 = Z8;
	let mut x2 = Z16;
	let mut live = k;
	let mut res = Z16;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = i95d9ed1b8264dd9e(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = splat64(0u64);
		let t6 = i693936ebc1b6e442(l, lid0, t0, t5, 0u64, x2, t4);
		x2 = bsl_w(t0, t6, x2);
		let t7 = t0 & live;
		let t8 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t9 = splat64(0u64);
	let t10 = splat64(24301u64);
	res = i693936ebc1b6e442(l, lid0, live, t9, 0u64, x2, t10);
	return res;
}

/// `delta_sort_items`.
pub(super) unsafe fn ie9ed637b859ec314(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0: R<2> = lo_n(x1);
	let t1 = x0 + cat_w_n(t0, Z2);
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	let t4 = clt_r(t3, x2);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, x2, t5);
	}
	{
		let t8 = Z2;
		t5 = bsl_r(t7, t8, t5);
	}
	res = t5;
	return res;
}

/// `clif_t_ld`.
pub(super) unsafe fn iea1843fdeb57e46e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo_n(x1);
	let t1: R<2> = lo_n(x2);
	let t2 = cat_w_n(t0, Z2) + cat_w_n(t1, Z2);
	x4 = i16e1c8cdb69e1692(l, lid0, live, x0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64_n(t4);
	}
	res = t3;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn iea200951c49cb80f(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<16> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z8;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i10d3742a93d8e7d5(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<8> = lo(t15);
			let t20: R<8> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z8), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = id26a7ef4e4c5e229(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = id26a7ef4e4c5e229(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z8);
	res = id26a7ef4e4c5e229(l, lid0, live, x1, t35);
	return res;
}

/// `stat_items`.
pub(super) unsafe fn iea4e7107905ef956(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn iea51d019b17d9400(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i52a33c8f4bf24118(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = t15 + t16;
		let t18 = splat(1u32);
		let t19 = t17 - t18;
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `sk_label_add`.
pub(super) unsafe fn iea88410a21df8653(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) -> bool {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(56u64);
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = live & t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(18768u64);
		let t9 = i2949c9afe1bb9537(l, lid0, t6, x0, x1);
		let t10: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r])));
		let t11: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r])));
		let t12 = cat_w(t10, t11);
		let t13 = t8 + t12;
		let t14 = t13 + splat64(0u64.wrapping_mul(8u64));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64((-1i64) as u64));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = t7 & live;
	if any(&t17) {
		res = 0i32 != 0;
		return res;
	}
	ie236cdb1b11211de(l, lid0, live, x0);
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t18 = x0 + splat64(18768u64);
	let t19: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t20: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t21 = cat_w(t19, t20);
	let t22 = t18 + t21;
	let t23 = t22 + splat64(0u64.wrapping_mul(8u64));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64((-1i64) as u64));
	let t26 = t25 & live;
	if any(&t26) {
		let t27 = x0 + splat64(18768u64);
		let t28: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t29: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = t31 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t32, live, x1);
		let t33 = x0 + splat64(18768u64);
		let t34: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t35: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t36 = cat_w(t34, t35);
		let t37 = t33 + t36;
		let t38 = t37 + splat64(1u64.wrapping_mul(8u64));
		let t39 = splat64(0i64 as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(56u64);
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = t41 + splat64(1u64);
		sta_u64(t40, live, t43);
	} else {
		let t44 = x0 + splat64(18768u64);
		let t45: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t46: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t47 = cat_w(t45, t46);
		let t48 = t44 + t47;
		let t49 = t48 + splat64(1u64.wrapping_mul(8u64));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(0i64 as u64));
		let t52 = t51 & live;
		if any(&t52) {
			let t53 = x0 + splat64(72u64);
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = t54 - splat64(1u64);
			sta_u64(t53, live, t56);
		}
	}
	let t57 = x0 + splat64(18768u64);
	let t58: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t59: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t60 = cat_w(t58, t59);
	let t61 = t57 + t60;
	let t62 = t61 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t62, live);
	let t63 = x0 + splat64(64u64);
	let t64 = lda_u64(t63, live);
	let t65 = splat64(2u64) * x4;
	let t66 = t65 * splat64(x2);
	let t67 = t66 + splat64(x2.wrapping_mul(x2));
	let t68 = t64 + t67;
	sta_u64(t63, live, t68);
	let t69 = x0 + splat64(18768u64);
	let t70: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t71: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t72 = cat_w(t70, t71);
	let t73 = t69 + t72;
	let t74 = t73 + splat64(1u64.wrapping_mul(8u64));
	let t75 = lda_u64(t74, live);
	let t76 = t75 + splat64((x2 as i64) as u64);
	sta_u64(t74, live, t76);
	res = 1i32 != 0;
	return res;
}

/// `text_same`.
pub(super) unsafe fn ieab211876483d105(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<8> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = id64b4f62672ed1c0(l, lid0, live, x0b, x0i);
	let t1 = id64b4f62672ed1c0(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5: R<8> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40))));
		let t6: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40))));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t7;
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = n32(t2, 0);
		let t11 = if any_n(&t10) { i777b2e698969b3c0(l, lid0, t10, n64(t9, 0)) } else { Z2 };
		let t12 = n32(t2, 1);
		let t13 = if any_n(&t12) { i777b2e698969b3c0(l, lid0.wrapping_add(8u32), t12, n64(t9, 1)) } else { Z2 };
		let t14 = n32(t2, 2);
		let t15 = if any_n(&t14) { i777b2e698969b3c0(l, lid0.wrapping_add(16u32), t14, n64(t9, 2)) } else { Z2 };
		let t16 = n32(t2, 3);
		let t17 = if any_n(&t16) { i777b2e698969b3c0(l, lid0.wrapping_add(24u32), t16, n64(t9, 3)) } else { Z2 };
		x4 = j32([t11, t13, t15, t17]);
		let t18: R<8> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40))));
		let t19: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40))));
		let t20 = cat_w(lo(t18), lo(t19));
		let t21 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t20;
		let t22 = cat_w(lo(t21), hi(t21));
		let t23 = n32(t2, 0);
		let t24 = if any_n(&t23) { i777b2e698969b3c0(l, lid0, t23, n64(t22, 0)) } else { Z2 };
		let t25 = n32(t2, 1);
		let t26 = if any_n(&t25) { i777b2e698969b3c0(l, lid0.wrapping_add(8u32), t25, n64(t22, 1)) } else { Z2 };
		let t27 = n32(t2, 2);
		let t28 = if any_n(&t27) { i777b2e698969b3c0(l, lid0.wrapping_add(16u32), t27, n64(t22, 2)) } else { Z2 };
		let t29 = n32(t2, 3);
		let t30 = if any_n(&t29) { i777b2e698969b3c0(l, lid0.wrapping_add(24u32), t29, n64(t22, 3)) } else { Z2 };
		x5 = j32([t24, t26, t28, t30]);
		let t31 = cne_r(x4, x5);
		let t32 = t2 & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		let t34 = t2 & live;
		if any(&t34) {
			let t35 = splat(0i32 as u32);
			let t36: R<8> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t35[r]))));
			let t37 = t34 & t36;
			{
				let t38 = splat((-1i32) as u32);
				let t39 = ceq_r(x4, t38);
				res = bsl_r(t37, t39, res);
				live = live & !t37;
			}
		}
		let t40 = t2 & live;
		t2 = t2 & live;
	}
	res
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn ieb04ff5a3a63b354(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = idafc51b2bb995be7(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ieb2ecfc5108f8295(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = i1b0cbfa1564e6a71(l, lid0, live, x0, x1, x3);
	let t0 = splat_n(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo_n(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any_n(&live) {
		let t5 = i520104b3bed38d0f(l, lid0, live, x0, x1, 1u32);
		let t6 = splat_n(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = t7 & live;
		if any_n(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i2a9c15b9e860e4ec(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat_n(1023u32);
			let t12 = x5 & t11;
			x7 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, t10, t12, 8u32);
			let t13 = splat_n(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo_n(t15);
			let t17 = shrv64_n(splat64_n(!0u64), t16);
			x8 = t17 & splat64_n(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64_n(9187201950435737471u64);
			let t19 = t18 + splat64_n(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64_n(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64_n(t22, splat64_n(0u64));
			let t24 = live & t23;
			if any_n(&t24) {
				let t25 = x7 & splat64_n(71777214294589695u64);
				let t26 = shr64_n(x7, 8u64 as u32);
				let t27 = t26 & splat64_n(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w_n(t24, t28, x7);
				let t29 = x7 & splat64_n(281470681808895u64);
				let t30 = shr64_n(x7, 16u64 as u32);
				let t31 = t30 & splat64_n(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w_n(t24, t32, x7);
				let t33 = splat_n(4294967295u32);
				let t34 = lo_n(x7) & t33;
				let t35 = shr64_n(x7, 32u64 as u32);
				let t36 = cat_w_n(t34, Z2) + t35;
				x7 = bsl_w_n(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo_n(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any_n(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any_n(&t39) { break; }
				let t41 = ic4a71c728c8a0bee(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w_n(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo_n(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_stc_window`.
pub(super) unsafe fn ieb7f078299bf7eb1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + x1;
	let t1 = x0 + x1;
	let t2 = splat_n(7u32);
	let t3 = lo_n(t1) & t2;
	let t4: R<2> = lo_n(t3);
	x4 = t0 - cat_w_n(t4, Z2);
	let t5 = addrs_w_n(x4, live);
	let t6 = x0 + x1;
	let t7 = lo_n(t6) & t2;
	let t8 = splat_n(8u32);
	x5 = t7 * t8;
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & splat64_n(x6);
	let t9 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
	let t10: R<2> = lo_n(x5);
	let t11 = shlv64_n(splat64_n(x6), t10);
	let t12 = !t11;
	let t13 = t9 & t12;
	let t14: R<2> = lo_n(x5);
	let t15 = shlv64_n(x2, t14);
	let t16 = t13 | t15;
	sta_u64_n(x4, live, t16);
	let t17 = Z2;
	let t18 = cne_r(x5, t17);
	let t19 = splat_n(x3);
	let t20 = x5 + t19;
	let t21 = splat_n(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = t18 & t22;
	let t24 = live & t23;
	{
		x7 = t21 - x5;
		let t25 = x4 + splat64_n(1u64.wrapping_mul(8u64));
		let t26: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t27 = ldj_u64_n(|j| (t26[j] as *const u8) as *const u8);
		let t28: R<2> = lo_n(x7);
		let t29 = shrv64_n(splat64_n(x6), t28);
		let t30 = !t29;
		let t31 = t27 & t30;
		let t32: R<2> = lo_n(x7);
		let t33 = shrv64_n(x2, t32);
		let t34 = t31 | t33;
		let t35 = x4 + splat64_n(1u64.wrapping_mul(8u64));
		let t36: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64_n(t35, t24, t34);
	}
}

/// `cache_order`.
pub(super) unsafe fn iec428e2b52731716(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2b: *const u8, x2i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	let t9 = n32(live, 0);
	let t10 = if any_n(&t9) { ia4305baf6a0da15d(l, lid0, t9, n64(x0, 0), n32(t3, 0), n32(t2, 0), n64(t8, 0)) } else { Z2 };
	let t11 = n32(live, 1);
	let t12 = if any_n(&t11) { ia4305baf6a0da15d(l, lid0.wrapping_add(8u32), t11, n64(x0, 1), n32(t3, 1), n32(t2, 1), n64(t8, 1)) } else { Z2 };
	let t13 = n32(live, 2);
	let t14 = if any_n(&t13) { ia4305baf6a0da15d(l, lid0.wrapping_add(16u32), t13, n64(x0, 2), n32(t3, 2), n32(t2, 2), n64(t8, 2)) } else { Z2 };
	let t15 = n32(live, 3);
	let t16 = if any_n(&t15) { ia4305baf6a0da15d(l, lid0.wrapping_add(24u32), t15, n64(x0, 3), n32(t3, 3), n32(t2, 3), n64(t8, 3)) } else { Z2 };
	res = j32([t10, t12, t14, t16]);
	return res;
}

/// `sw_of`.
pub(super) unsafe fn iec4d307925780fa8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> [[u8; 40]; 8] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z2; 9];
	let mut x3_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any_n(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w_n(x3_0, live);
	let t1 = splat_n(320u32);
	let t2 = id28abd1ba1f27ae7(l, lid0, live, t1);
	let t3 = splat_n(4194304u32);
	x4 = t2 + t3;
	let t4 = splat_n(64u32);
	let t5 = x1 + t4;
	let t6 = splat_n(1u32);
	let t7 = t5 - t6;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3_8 = x4;
	let t8 = splat_n(8u32);
	let t9 = t8 * x1;
	let t10 = x4 + t9;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = x5 + t6;
	let t12 = t8 * t11;
	let t13 = x4 + t12;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = ibb8355b0eff67020(l, lid0, live, x1);
	let t15 = splat_n(16u32);
	let t16 = t15 * t14;
	let t17 = x4 + t16;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = t8 * x2;
	let t19 = x4 + t18;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat_n(4u32);
	let t21 = t20 * x2;
	let t22 = x4 + t21;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = t20 * x2;
	let t24 = x4 + t23;
	x4 = id28abd1ba1f27ae7(l, lid0, live, t24);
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

/// `umax`.
pub(super) unsafe fn iec923a33b47f9a1a(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = cgt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn iec9625c22b56c515(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `src_place_pass`.
pub(super) unsafe fn iecae651861231d96(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(x2);
	x8 = i0902f18352205842(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat_n(x2);
	x9 = i397e4d1c91686893(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat_n(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo_n(t4);
	let t6 = x3 + cat_w_n(t5, Z2);
	let t7 = addrs_w_n(t6, live);
	let t8 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	let t9 = x1 + splat64_n(x2 as u64);
	let t10 = addrs_w_n(t9, live);
	let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = if44fdd206ca3917f(l, lid0, live, x0b, x0i, x3, x8, x6, t11, x7);
	let t13 = t2 * t12;
	let t14 = x9 + t13;
	let t15: R<2> = lo_n(t14);
	let t16 = x3 + cat_w_n(t15, Z2);
	sta_u32_n(t16, live, t8);
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn ied47ec8e8577e8b9(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn iedd3d2d7ca4adc61(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z4; 4];
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = splat64_n(arg0 as usize as u64);
		let t11 = splat_n((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifa34a76351e5b729(l, lid0, live, t10, t11);
		let t12 = addrs_w_n(x10, live);
		let t13 = splat64_n(arg0 as usize as u64);
		let t14 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t13, t14);
		let t15 = addrs_w_n(x11, live);
		let t16 = x10 + splat64_n(328u64);
		let t17: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64_n(|j| (t17[j] as *const u8) as *const u8);
		let t18 = splat64_n(8u64) * x12;
		let t19 = splat64_n(16u64) + t18;
		let t20 = x11 + splat64_n(320u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64_n(t20, live, t19);
		let t22 = x11 + splat64_n(328u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64_n(t22, live, x12);
		let t24 = x10 + splat64_n(336u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t28 = cat_w_n(t26, t27);
		let t29 = t24 + t28;
		let t30 = addrs_w_n(t29, live);
		x13 = ldj_u64_n(|j| (t30[j] as *const u8) as *const u8);
		let t31 = x13 * x13;
		let t32 = x11 + splat64_n(336u64);
		let t33: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t36 = cat_w_n(t34, t35);
		let t37 = t32 + t36;
		sta_u64_n(t37, live, t31);
	}
}

/// `cache_sizes`.
pub(super) unsafe fn iedd869edb8aa8edb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = [[0u8; 16]; 8];
	let mut live = k;
	let mut res = Z2;
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z2;
	let t2 = iota_n(0u32);
	let t3 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words2(t2);
	stj_u32_n(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w_n(t7, t8);
	let t10 = splat64_n((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w_n(lo_n(t10), hi_n(t10));
	res = ia2f458e1108eda79(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn iee2129524f52c3fd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64_n(x0, splat64_n(0u64));
	let t1 = t0 & live;
	if any_n(&t1) {
		let t2 = splat_n(x1);
		let t3 = i92252c99fc7a4757(l, lid0, live, x0, t2);
	}
}

/// `kill_place`.
pub(super) unsafe fn iee631bfa5d214a76(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat_n(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = x1 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x9 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = x5 - x8;
	x10 = x7 + t11;
	let t12 = x3 - x7;
	let t13 = clt_r(t12, x6);
	let mut t14 = Z2;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, x3, t14);
	}
	{
		let t17 = x7 + x6;
		t14 = bsl_r(t16, t17, t14);
	}
	x11 = t14;
	x12 = x7;
	let mut t18 = live;
	loop {
		let t19 = clt_r(x12, x11);
		t18 = t18 & t19;
		if !any_n(&t18) { break; }
		let mut t20 = Z2;
		let t21 = ceq_r(x12, x8);
		let t22 = t18 & t21;
		if any_n(&t22) {
			t20 = t20 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t20[r])));
		if any_n(&t23) {
			x13 = x12;
			let t24 = x11 - x12;
			let t25 = clt_r(t24, x4);
			let mut t26 = Z2;
			let t27 = t23 & t25;
			let t28 = t23 & !t25;
			{
				t26 = bsl_r(t27, x11, t26);
			}
			{
				let t29 = x12 + x4;
				t26 = bsl_r(t28, t29, t26);
			}
			x14 = t26;
			let mut t30 = t23;
			loop {
				let t31 = clt_r(x13, x14);
				t30 = t30 & t31;
				if !any_n(&t30) { break; }
				let t32 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-1))));
				let t33 = t5 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo_n(t34);
				let t36 = x1 + cat_w_n(t35, Z2);
				let t37 = addrs_w_n(t36, t30);
				let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
				let t39 = i455bae14c720f7a5(l, lid0, t30, x0b, x0i, t38, x9);
				let t40 = t30 & t39;
				{
					let t41 = splat_n(1u32);
					let t42 = x15 + t41;
					x13 = bsl_r(t40, t42, x13);
				}
				let t43 = t30 & !t39;
				{
					x14 = bsl_r(t43, x15, x14);
				}
			}
			let t44 = x13 - x12;
			let t45 = x10 + t44;
			x10 = bsl_r(t23, t45, x10);
		}
		let t46 = t18 & live;
		let t47 = x12 + x4;
		x12 = bsl_r(t46, t47, x12);
	}
	res = x10;
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn ieeca98f2b961e5ec(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i9b066c806f799f32(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_seal_inner`.
pub(super) unsafe fn ief989781f0a387fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [Z2; 4];
	let mut x11 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
		let t11 = iota_n(0u32);
		let t12 = ix_on_n(live, t11);
		x10_100 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(100) as *const u8, t12, 128);
		let t13 = ix_on_n(live, t11);
		x10_112 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(112) as *const u8, t13, 128);
		let t14 = splat64_n(arg0 as usize as u64);
		let t15 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t14, t15);
		let t16 = addrs_w_n(x11, live);
		let t17 = splat_n(384u32);
		let t18 = x10_112 - t17;
		let t19 = x11 + splat64_n(352u64);
		let t20: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(352u64 as u64 as usize));
		let t21 = cat_w_n(lo_n(t18), Z2);
		sta_u64_n(t19, live, t21);
		i80d8b1bcbe3525f0(l, lid0, live, x11, x10_100);
	}
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `docs_seal`.
pub(super) unsafe fn if0688042dfb22207(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = t0 * x1;
	let t2 = splat(32u32);
	let t3 = t2 + t1;
	let t4 = x0 + splat64(320u64);
	let t5 = cat_w(lo(t3), Z8);
	sta_u64(t4, live, t5);
	let t6 = x0 + splat64(328u64);
	let t7 = cat_w(lo(x1), Z8);
	sta_u64(t6, live, t7);
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn if0c9649224330cf6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		ie2a4beb991e8a0cf(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if0e0c479d421a846(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i2eb4cecb1cf74690(l, lid0, live, x0, x1, x2);
	let t1 = iaf29fa530fc3ee75(l, lid0, live, x0, t0);
	res = i1921db462f009ac9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `probe_of`.
pub(super) unsafe fn if12dd258eb9f1f5e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> [[u8; 112]; 8] {
	let mut x4 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any_n(&live) { return res; }
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = iota_n(0u32);
	let t2 = words2(t1);
	stj_u64_n(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 112));
	let t3 = splat_n(x1);
	let t4 = words2(t1);
	stj_u32_n(live, t3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat_n(4294967295u32);
	let t6 = words2(t1);
	stj_u32_n(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = splat_n(x1);
	let t8 = words2(t1);
	stj_u32_n(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = splat_n(x2);
	let t10 = words2(t1);
	stj_u32_n(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words2(t1);
	stj_u64_n(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = splat_n(2u32);
	let t13 = words2(t1);
	stj_u32_n(live, t12, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = words2(t1);
	stj_u32_n(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = Z2;
	let t16 = words2(t1);
	stj_u32_n(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t16[j] as usize * 112));
	let t17 = words2(t1);
	stj_u32_n(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `rr_child`.
pub(super) unsafe fn if2ba0d206ce747d8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifbe0c8f5fe315330(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat_n(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = id34146d0a5cacfcb(l, lid0, t0, x0, x3);
		let t4 = splat_n(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i56a3169ecac3ff5b(l, lid0, t7, x0, x1, x3);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t8 = splat_n(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `phase_digests`.
pub(super) unsafe fn if2c2ee0f06a04c7c(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [Z8; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z16; 4];
	let mut live = splat(u32::MAX);
	x7 = i52a33c8f4bf24118(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t1 = splat(64u32);
		let t2 = x3 * t1;
		let t3 = splat(x9);
		let t4 = t2 + t3;
		let t5 = iota(x4);
		x10 = t4 + t5;
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = t8 & t6;
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = t14 * x10;
			let t16 = t13 + t15;
			let t17: R<8> = lo(t16);
			let t18 = t11 + cat_w(t17, Z8);
			let t19 = lda_u32(t18, x11);
			let t20 = ie98f606f4d52c125(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t23, 64);
			let t25 = t14 * x10;
			let t26 = t24 + t25;
			let t27: R<8> = lo(t26);
			let t28 = t22 + cat_w(t27, Z8);
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = Z16;
			let t33 = x11 & t31;
			let t34 = x11 & !t31;
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = splat64(0u64) - x12;
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = i3fc411b50277180c(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = x8 + x13_0;
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x10;
			let t46 = t43 + t45;
			let t47: R<8> = lo(t46);
			let t48 = t41 + cat_w(t47, Z8);
			sta_u64(t48, x11, t38);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t49 = iota(x4);
		let t50 = Z8;
		let t51 = ceq_r(t49, t50);
		let t52 = live & t51;
		if any(&t52) {
			let t53 = iota(x2i);
			let t54 = ix_on(t52, t53);
			let t55 = ld_u64(x2b as *const u8, t54, 40);
			let t56 = ix_on(t52, t53);
			let t57 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t56, 40);
			let t58 = splat(8u32);
			let t59 = t58 * x3;
			let t60 = t57 + t59;
			let t61: R<8> = lo(t60);
			let t62 = t55 + cat_w(t61, Z8);
			sta_u64(t62, t52, x8);
		}
	}
}

/// `src_get`.
pub(super) unsafe fn if3721bed1aeb5b8f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64_n(t2, splat64_n(0u64));
	let t4 = live & t3;
	if any_n(&t4) {
		let t5 = ix_on_n(t4, t0);
		let t6 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i64ca4bf1e36de82e(l, lid0, t4, t6, x1, x2);
		res = bsl_w_n(t4, t7, res);
		live = live & !t4;
	}
	if any_n(&live) {
		let t8 = ib9ca377d109d2ecc(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = Z4;
		let t10 = live & x4;
		let t11 = live & !x4;
		if any_n(&t10) {
			let t12 = ix_on_n(t10, t0);
			let t13 = ld_u64_n(x0b as *const u8, t12, 40);
			let t14 = ix_on_n(t10, t0);
			let t15 = ld_u32_n(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = ie6d83da4ca3fb487(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w_n(t10, t16, t9);
		}
		if any_n(&t11) {
			let t17 = ia88c55366042daa9(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w_n(t11, t17, t9);
		}
		res = bsl_w_n(live, t9, res);
		live = live & !live;
	}
	res
}

/// `n_add`.
pub(super) unsafe fn if378b687cd2e3c0b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(4u64);
	let t4 = addrs_w_n(t3, live);
	res = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn if37f7bfef69d0f26(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = splat_n(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits_n(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: u64 = (t3[8 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words4(x0);
				t6[j] = x0_j as u32;
				t6[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs4(t6);
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				x1 = regs2(t7);
			}
			break;
		}
		let t8 = ge64_n(x0, splat64_n(128u64));
		t0 = t0 & t8;
		if !any_n(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x0 = shr64_n(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `src_arity`.
pub(super) unsafe fn if42ccfb65eb1e3be(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64_n(0u64);
	let t4 = addrs_w_n(t3, live);
	res = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	return res;
}

/// `src_place`.
pub(super) unsafe fn if44fdd206ca3917f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat_n(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = x1 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x9 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = x5 - x8;
	x10 = x7 + t11;
	let t12 = x3 - x7;
	let t13 = clt_r(t12, x6);
	let mut t14 = Z2;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, x3, t14);
	}
	{
		let t17 = x7 + x6;
		t14 = bsl_r(t16, t17, t14);
	}
	x11 = t14;
	x12 = x7;
	let mut t18 = live;
	loop {
		let t19 = clt_r(x12, x11);
		t18 = t18 & t19;
		if !any_n(&t18) { break; }
		let mut t20 = Z2;
		let t21 = ceq_r(x12, x8);
		let t22 = t18 & t21;
		if any_n(&t22) {
			t20 = t20 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t20[r])));
		if any_n(&t23) {
			x13 = x12;
			let t24 = x11 - x12;
			let t25 = clt_r(t24, x4);
			let mut t26 = Z2;
			let t27 = t23 & t25;
			let t28 = t23 & !t25;
			{
				t26 = bsl_r(t27, x11, t26);
			}
			{
				let t29 = x12 + x4;
				t26 = bsl_r(t28, t29, t26);
			}
			x14 = t26;
			let mut t30 = t23;
			loop {
				let t31 = clt_r(x13, x14);
				t30 = t30 & t31;
				if !any_n(&t30) { break; }
				let t32 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-1))));
				let t33 = t5 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo_n(t34);
				let t36 = x1 + cat_w_n(t35, Z2);
				let t37 = addrs_w_n(t36, t30);
				let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
				let t39 = i01fe443dfaa5cc32(l, lid0, t30, x0b, x0i, t38, x9);
				let t40 = t30 & t39;
				{
					let t41 = splat_n(1u32);
					let t42 = x15 + t41;
					x13 = bsl_r(t40, t42, x13);
				}
				let t43 = t30 & !t39;
				{
					x14 = bsl_r(t43, x15, x14);
				}
			}
			let t44 = x13 - x12;
			let t45 = x10 + t44;
			x10 = bsl_r(t23, t45, x10);
		}
		let t46 = t18 & live;
		let t47 = x12 + x4;
		x12 = bsl_r(t46, t47, x12);
	}
	res = x10;
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn if47e88e206054137(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn if4a6dbd08bf86271(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i16103b4daae2b3ff(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_gone`.
pub(super) unsafe fn if4c1d4072197b964(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z2; 5];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x1b as *const u8, t1, 64);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x1b as *const u8, t3, 64);
	let t5 = ix_on_n(live, t0);
	let t6 = ld_u32_n(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on_n(live, t0);
	let t8 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat_n(24u32);
	let t10 = i0902f18352205842(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat_n(4u32);
	let t12 = t11 * x3;
	let t13 = t10 + t12;
	let t14: R<2> = lo_n(t13);
	let t15 = t2 + cat_w_n(t14, Z2);
	let t16 = addrs_w_n(t15, live);
	x4 = ldj_u32_n(|j| (t16[j] as *const u8) as *const u8);
	let t17 = ix_on_n(live, t0);
	let t18 = ld_u64_n(x1b as *const u8, t17, 64);
	let t19 = ix_on_n(live, t0);
	let t20 = ld_u32_n(x1b.wrapping_add(24u64 as usize) as *const u8, t19, 64);
	let t21 = t11 * x4;
	let t22 = t20 + t21;
	let t23: R<2> = lo_n(t22);
	let t24 = t18 + cat_w_n(t23, Z2);
	let t25 = addrs_w_n(t24, live);
	let t26 = ldj_u32_n(|j| (t25[j] as *const u8) as *const u8);
	let t27 = i849609501dece698(l, lid0, live, x1b, x1i, t26);
	let t28 = iota_n(0u32);
	let t29 = ix_on_n(live, t28);
	x5_0 = ld_u32_n((t27.as_ptr() as *const u8) as *const u8, t29, 24);
	let t30 = ix_on_n(live, t28);
	x5_16 = ld_u32_n((t27.as_ptr() as *const u8).wrapping_add(16) as *const u8, t30, 24);
	let t31 = ix_on_n(live, t28);
	x5_20 = ld_u32_n((t27.as_ptr() as *const u8).wrapping_add(20) as *const u8, t31, 24);
	x6 = x3 - x5_0;
	let t32 = cge_r(x6, x5_16);
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any_n(&live) {
		let t34 = i271e05f276ffb34c(l, lid0, live, x2);
		let t35 = x5_20 + x6;
		let t36 = i71967ff861334fdc(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		i622b6e86802ea966(l, lid0, live, x2, t34, t35, 0u32, t36);
		let t37 = i271e05f276ffb34c(l, lid0, live, x2);
		let t38 = x5_20 + x6;
		let t39 = ix_on_n(live, t0);
		let t40 = ld_u64_n(x1b as *const u8, t39, 64);
		let t41 = ix_on_n(live, t0);
		let t42 = ld_u32_n(x1b.wrapping_add(44u64 as usize) as *const u8, t41, 64);
		let t43 = t11 * x4;
		let t44 = t42 + t43;
		let t45: R<2> = lo_n(t44);
		let t46 = t40 + cat_w_n(t45, Z2);
		let t47 = addrs_w_n(t46, live);
		let t48 = ldj_u32_n(|j| (t47[j] as *const u8) as *const u8);
		let t49 = cat_w_n(lo_n(t48), Z2);
		i622b6e86802ea966(l, lid0, live, x2, t37, t38, 1u32, t49);
	}
}

/// `consolidate_places_inner`.
pub(super) unsafe fn if4d210b6baf82752(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on_n(live, t14);
		let t35 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on_n(live, t14);
		let t37 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = i0902f18352205842(l, lid0, live, t33, t1, t35, t37);
		let t38 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any_n(&t40) {
			if4c1d4072197b964(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on_n(live, t14);
		let t43 = ld_u32_n((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(x9, t45);
		let t47 = live & t46;
		if any_n(&t47) {
			let t48 = ic54027f278cd81cb(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			i6b8982f00ac6e1b4(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on_n(live, t14);
		let t51 = ld_u32_n((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = ic54027f278cd81cb(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on_n(live, t14);
		let t54 = ld_u32_n((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat_n(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any_n(&t59) {
			let t60 = ic54027f278cd81cb(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			i3ea78fc24a20253d(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `sk_group_emit`.
pub(super) unsafe fn if5094dfc6c3d9105(l: &Launch, lid0: u32, x0: R<16>, x1: R<16>, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<8> {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z8; 15];
	let [mut x11, mut x26] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = Z8;
	let t8 = ceq_r(t6, t7);
	let t9 = t5 & t8;
	{
		let t10 = x1 + splat64(x2 as u64);
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255))));
		let t13 = x1 + splat64(x2.wrapping_add(1u32) as u64);
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat(x2.wrapping_add(2u32));
		let t16 = i3d04a19cad9993a6(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = x0 + splat64(80u64);
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t23: R<8> = lo(t18);
			let t24 = t21 + cat_w(t23, Z8);
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = t26 + x7;
			let t28 = t27 + t18;
			let t29: R<8> = lo(t28);
			let t30 = x1 + cat_w(t29, Z8);
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = t31 & t34;
			if !any(&t31) { break; }
			let t35 = x0 + splat64(80u64);
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t37: R<8> = lo(t32);
			let t38 = t35 + cat_w(t37, Z8);
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = t40 + x7;
			let t42 = t41 + t32;
			let t43: R<8> = lo(t42);
			let t44 = x1 + cat_w(t43, Z8);
			sta_u8(t44, t31, t39);
			let t45 = t31 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = x7 + t46;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = Z16;
		let t50 = !t48;
		if any(&t48) {
			let t51 = x0 + splat64(336u64);
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t53: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r])));
			let t54: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r])));
			let t55 = cat_w(t53, t54);
			let t56 = t51 + t55;
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: R<16>;
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64) as u64);
					let t65 = i1cee105e20ee723a(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = i1cee105e20ee723a(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = Z8;
		let t69 = !t67;
		if any(&t67) {
			let t70: R<8>;
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64((t72[32 + j] as u64) << 32 | t72[j] as u64);
					let t76 = splat(u32::MAX);
					let t77 = n32(t76, 0);
					let t78 = if any_n(&t77) { if37f7bfef69d0f26(l, lid0, t77, n64(t75, 0)) } else { Z2 };
					let t79 = n32(t76, 1);
					let t80 = if any_n(&t79) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t79, n64(t75, 1)) } else { Z2 };
					let t81 = n32(t76, 2);
					let t82 = if any_n(&t81) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t81, n64(t75, 2)) } else { Z2 };
					let t83 = n32(t76, 3);
					let t84 = if any_n(&t83) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t83, n64(t75, 3)) } else { Z2 };
					let t85 = j32([t78, t80, t82, t84]);
					t73[j] = vgetq_lane_u32::<0>(t85[0]);
				}
				t70 = regs8(t73);
			} else {
				let t86 = n32(t67, 0);
				let t87 = if any_n(&t86) { if37f7bfef69d0f26(l, lid0, t86, n64(x11, 0)) } else { Z2 };
				let t88 = n32(t67, 1);
				let t89 = if any_n(&t88) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t88, n64(x11, 1)) } else { Z2 };
				let t90 = n32(t67, 2);
				let t91 = if any_n(&t90) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t90, n64(x11, 2)) } else { Z2 };
				let t92 = n32(t67, 3);
				let t93 = if any_n(&t92) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t92, n64(x11, 3)) } else { Z2 };
				t70 = j32([t87, t89, t91, t93]);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t94 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t95 = iota(0u32);
		x12_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t95, 8);
		x12_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t95, 8);
		let t96 = ne64(x1, splat64(0u64));
		let t97 = clt_r(t47, t46);
		let t98 = t96 & t97;
		{
			let t99 = splat(x2);
			let t100 = t99 + x7;
			let t101 = t100 + x12_0;
			let t102 = n32(t98, 0);
			let t103 = if any_n(&t102) { i1e46a96656f28df3(l, lid0, t102, n64(x1, 0), n32(t101, 0), n64(x11, 0)) } else { Z2 };
			let t104 = n32(t98, 1);
			let t105 = if any_n(&t104) { i1e46a96656f28df3(l, lid0.wrapping_add(8u32), t104, n64(x1, 1), n32(t101, 1), n64(x11, 1)) } else { Z2 };
			let t106 = n32(t98, 2);
			let t107 = if any_n(&t106) { i1e46a96656f28df3(l, lid0.wrapping_add(16u32), t106, n64(x1, 2), n32(t101, 2), n64(x11, 2)) } else { Z2 };
			let t108 = n32(t98, 3);
			let t109 = if any_n(&t108) { i1e46a96656f28df3(l, lid0.wrapping_add(24u32), t108, n64(x1, 3), n32(t101, 3), n64(x11, 3)) } else { Z2 };
			let t110 = j32([t103, t105, t107, t109]);
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	let t111 = ceq_r(x6, t7);
	if any(&t111) {
		let t112 = x0 + splat64(16u64);
		let t113: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t114 = ldj_u64(|j| (t113[j] as *const u8) as *const u8);
		x13 = lo(t114);
		let t115 = cat_w(lo(x13), Z8);
		x14 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t115);
		x15 = 0u32;
		loop {
			let t116 = splat(x15);
			let t117 = clt_r(t116, x13);
			if !any(&t117) { break; }
			let t118 = x0 + splat64(1360u64);
			let t119: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t120 = t118 + splat64((x15 as u64).wrapping_mul(16u64));
			let t121: [usize; 32] = core::array::from_fn(|j| t119[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t122 = t120 + splat64(0u64.wrapping_mul(8u64));
			let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t124 = ldj_u64(|j| (t123[j] as *const u8) as *const u8);
			let t125 = i1cee105e20ee723a(l, lid0, splat(u32::MAX), t124);
			let t126 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t125);
			let t127 = x0 + splat64(1360u64);
			let t128: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t129 = t127 + splat64((x15 as u64).wrapping_mul(16u64));
			let t130: [usize; 32] = core::array::from_fn(|j| t128[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t131 = t129 + splat64(1u64.wrapping_mul(8u64));
			let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t133 = ldj_u64(|j| (t132[j] as *const u8) as *const u8);
			let t134 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t133);
			x14 = x14.wrapping_add(t126.wrapping_add(t134));
			let t135 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t136 = ne64(x1, splat64(0u64));
		let t137 = ceq_r(t6, t7);
		let t138 = t136 & t137;
		{
			let t139 = splat(x2);
			let t140 = t139 + x7;
			let t141 = cat_w(lo(x13), Z8);
			x16 = i3d04a19cad9993a6(l, lid0, t138, x1, t140, t141);
			x17 = 0u32;
			loop {
				let t142 = splat(x17);
				let t143 = clt_r(t142, x13);
				let t144 = t143 & t138;
				if !any(&t144) { break; }
				let t145 = x0 + splat64(1360u64);
				let t146: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t147 = t145 + splat64((x17 as u64).wrapping_mul(16u64));
				let t148: [usize; 32] = core::array::from_fn(|j| t146[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t149 = t147 + splat64(0u64.wrapping_mul(8u64));
				let t150: [usize; 32] = core::array::from_fn(|j| t148[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t151 = ldj_u64(|j| (t150[j] as *const u8) as *const u8);
				let t152 = i1cee105e20ee723a(l, lid0, t138, t151);
				let t153 = i3d04a19cad9993a6(l, lid0, t138, x1, x16, t152);
				let t154 = x0 + splat64(1360u64);
				let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t156 = t154 + splat64((x17 as u64).wrapping_mul(16u64));
				let t157: [usize; 32] = core::array::from_fn(|j| t155[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t158 = t156 + splat64(1u64.wrapping_mul(8u64));
				let t159: [usize; 32] = core::array::from_fn(|j| t157[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t160 = ldj_u64(|j| (t159[j] as *const u8) as *const u8);
				x16 = i3d04a19cad9993a6(l, lid0, t138, x1, t153, t160);
				let t161 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t162 = splat(x14);
		res = x7 + t162;
		return res;
	}
	let t163 = splat(2u32);
	let t164 = ceq_r(x6, t163);
	if any(&t164) {
		let t165 = x0 + splat64(48u64);
		let t166: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t167 = ldj_u64(|j| (t166[j] as *const u8) as *const u8);
		x18 = lo(t167);
		x19 = t7;
		x20 = x3;
		let mut t168 = live;
		loop {
			let t169 = bits(&t168);
			if t169.count_ones() <= 2 {
				let mut t170 = t169;
				while t170 != 0 {
					let j = t170.trailing_zeros() as usize;
					t170 &= t170 - 1;
					let t171 = words16(x0);
					let mut x0_j: *const u8 = ((t171[32 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8;
					let t172 = words8(x18);
					let mut x18_j: u32 = t172[j];
					let t173 = words8(x19);
					let mut x19_j: u32 = t173[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t174: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t174 {
							t174 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t175: u32;
						if t174 {
							t175 = 1u32;
						} else {
							t175 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t175);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t176 = words8(x19);
					t176[j] = x19_j as u32;
					x19 = regs8(t176);
				}
				break;
			}
			let t177 = iota(x20);
			let t178 = clt_r(t177, x18);
			t168 = t168 & t178;
			if !any(&t168) { break; }
			let t179 = x0 + splat64(18768u64);
			let t180: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t181: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t177[r])));
			let t182: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t177[r])));
			let t183 = cat_w(t181, t182);
			let t184 = t179 + t183;
			let t185 = t184 + splat64(0u64.wrapping_mul(8u64));
			let t186 = lda_u64(t185, t168);
			let t187 = ne64(t186, splat64((-1i64) as u64));
			let t188 = x0 + splat64(18768u64);
			let t189: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t190: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t177[r])));
			let t191: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t177[r])));
			let t192 = cat_w(t190, t191);
			let t193 = t188 + t192;
			let t194 = t193 + splat64(1u64.wrapping_mul(8u64));
			let t195 = lda_u64(t194, t168);
			let t196 = lt64s(splat64(0i64 as u64), t195);
			let t197 = t187 & t196;
			let mut t198 = Z8;
			let t199 = t168 & t197;
			let t200 = t168 & !t197;
			{
				let t201 = splat(1u32);
				t198 = bsl_r(t199, t201, t198);
			}
			{
				t198 = bsl_r(t200, t7, t198);
			}
			let t202 = x19 + t198;
			x19 = bsl_r(t168, t202, x19);
			let t203 = t168 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t204 = i72356638ef934b81(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t204);
		let t205 = ne64(x1, splat64(0u64));
		let t206 = ceq_r(t6, t7);
		let t207 = t205 & t206;
		{
			let t208 = splat(x2);
			let t209 = t208 + x7;
			let t210 = cat_w(lo(x19), Z8);
			let t211 = i78af36a2b5e79b49(l, lid0, t207, x1, t209, t210);
		}
		let t212 = cat_w(lo(x19), Z8);
		let t213 = ie7c9ed67ddbd27fe(l, lid0, splat(u32::MAX), t212);
		x7 = x7 + t213;
		x21 = 0u32;
		loop {
			let t214 = splat(x21);
			let t215 = clt_r(t214, x18);
			if !any(&t215) { break; }
			x22 = x3.wrapping_add(x21);
			let t216 = iota(x22);
			let t217 = clt_r(t216, x18);
			let t218 = x0 + splat64(18768u64);
			let t219: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t220: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
			let t221: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
			let t222 = cat_w(t220, t221);
			let t223 = t218 + t222;
			let t224 = t223 + splat64(0u64.wrapping_mul(8u64));
			let t225 = lda_u64(t224, splat(u32::MAX));
			let t226 = ne64(t225, splat64((-1i64) as u64));
			let t227 = t217 & t226;
			let t228 = x0 + splat64(18768u64);
			let t229: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t230: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
			let t231: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
			let t232 = cat_w(t230, t231);
			let t233 = t228 + t232;
			let t234 = t233 + splat64(1u64.wrapping_mul(8u64));
			let t235 = lda_u64(t234, splat(u32::MAX));
			let t236 = lt64s(splat64(0i64 as u64), t235);
			x23 = t227 & t236;
			let mut t237 = Z8;
			let t238 = !x23;
			if any(&x23) {
				let t239 = x0 + splat64(18768u64);
				let t240: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t241: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
				let t242: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
				let t243 = cat_w(t241, t242);
				let t244 = t239 + t243;
				let t245 = t244 + splat64(0u64.wrapping_mul(8u64));
				let t246 = lda_u64(t245, x23);
				let t247 = n32(x23, 0);
				let t248 = if any_n(&t247) { if37f7bfef69d0f26(l, lid0, t247, n64(t246, 0)) } else { Z2 };
				let t249 = n32(x23, 1);
				let t250 = if any_n(&t249) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t249, n64(t246, 1)) } else { Z2 };
				let t251 = n32(x23, 2);
				let t252 = if any_n(&t251) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t251, n64(t246, 2)) } else { Z2 };
				let t253 = n32(x23, 3);
				let t254 = if any_n(&t253) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t253, n64(t246, 3)) } else { Z2 };
				let t255 = j32([t248, t250, t252, t254]);
				let t256 = x0 + splat64(18768u64);
				let t257: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t258: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
				let t259: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
				let t260 = cat_w(t258, t259);
				let t261 = t256 + t260;
				let t262 = t261 + splat64(1u64.wrapping_mul(8u64));
				let t263 = lda_u64(t262, x23);
				let t264 = n32(x23, 0);
				let t265 = if any_n(&t264) { if37f7bfef69d0f26(l, lid0, t264, n64(t263, 0)) } else { Z2 };
				let t266 = n32(x23, 1);
				let t267 = if any_n(&t266) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t266, n64(t263, 1)) } else { Z2 };
				let t268 = n32(x23, 2);
				let t269 = if any_n(&t268) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t268, n64(t263, 2)) } else { Z2 };
				let t270 = n32(x23, 3);
				let t271 = if any_n(&t270) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t270, n64(t263, 3)) } else { Z2 };
				let t272 = j32([t265, t267, t269, t271]);
				let t273 = t255 + t272;
				t237 = bsl_r(x23, t273, t237);
			}
			{
				t237 = bsl_r(t238, t7, t237);
			}
			let t274 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t237, x3, x4, arg8);
			let t275 = iota(0u32);
			x24_0 = ld_u32((t274.as_ptr() as *const u8) as *const u8, t275, 8);
			x24_4 = ld_u32((t274.as_ptr() as *const u8).wrapping_add(4) as *const u8, t275, 8);
			let t276 = ne64(x1, splat64(0u64));
			let t277 = t276 & x23;
			{
				let t278 = splat(x2);
				let t279 = t278 + x7;
				let t280 = t279 + x24_0;
				let t281 = x0 + splat64(18768u64);
				let t282: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t283: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
				let t284: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
				let t285 = cat_w(t283, t284);
				let t286 = t281 + t285;
				let t287 = t286 + splat64(0u64.wrapping_mul(8u64));
				let t288 = lda_u64(t287, t277);
				let t289 = n32(t277, 0);
				let t290 = if any_n(&t289) { i1e46a96656f28df3(l, lid0, t289, n64(x1, 0), n32(t280, 0), n64(t288, 0)) } else { Z2 };
				let t291 = n32(t277, 1);
				let t292 = if any_n(&t291) { i1e46a96656f28df3(l, lid0.wrapping_add(8u32), t291, n64(x1, 1), n32(t280, 1), n64(t288, 1)) } else { Z2 };
				let t293 = n32(t277, 2);
				let t294 = if any_n(&t293) { i1e46a96656f28df3(l, lid0.wrapping_add(16u32), t293, n64(x1, 2), n32(t280, 2), n64(t288, 2)) } else { Z2 };
				let t295 = n32(t277, 3);
				let t296 = if any_n(&t295) { i1e46a96656f28df3(l, lid0.wrapping_add(24u32), t295, n64(x1, 3), n32(t280, 3), n64(t288, 3)) } else { Z2 };
				let t297 = j32([t290, t292, t294, t296]);
				let t298 = x0 + splat64(18768u64);
				let t299: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t300: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t216[r])));
				let t301: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t216[r])));
				let t302 = cat_w(t300, t301);
				let t303 = t298 + t302;
				let t304 = t303 + splat64(1u64.wrapping_mul(8u64));
				let t305 = lda_u64(t304, t277);
				let t306 = n32(t277, 0);
				let t307 = if any_n(&t306) { i1e46a96656f28df3(l, lid0, t306, n64(x1, 0), n32(t297, 0), n64(t305, 0)) } else { Z2 };
				let t308 = n32(t277, 1);
				let t309 = if any_n(&t308) { i1e46a96656f28df3(l, lid0.wrapping_add(8u32), t308, n64(x1, 1), n32(t297, 1), n64(t305, 1)) } else { Z2 };
				let t310 = n32(t277, 2);
				let t311 = if any_n(&t310) { i1e46a96656f28df3(l, lid0.wrapping_add(16u32), t310, n64(x1, 2), n32(t297, 2), n64(t305, 2)) } else { Z2 };
				let t312 = n32(t277, 3);
				let t313 = if any_n(&t312) { i1e46a96656f28df3(l, lid0.wrapping_add(24u32), t312, n64(x1, 3), n32(t297, 3), n64(t305, 3)) } else { Z2 };
				let t314 = j32([t307, t309, t311, t313]);
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t315 = splat(1u32);
	x25 = ceq_r(x6, t315);
	let mut t316 = Z16;
	let t317 = !x25;
	{
		let t318 = x0 + splat64(2384u64);
		let t319: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t316 = bsl_w(x25, t318, t316);
	}
	{
		let t320 = x0 + splat64(51536u64);
		let t321: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t316 = bsl_w(t317, t320, t316);
	}
	x26 = t316;
	let t322 = addrs_w(x26, splat(u32::MAX));
	let mut t323 = Z8;
	let t324 = !x25;
	{
		let t325 = splat(4096u32);
		t323 = bsl_r(x25, t325, t323);
	}
	{
		let t326 = splat(8192u32);
		t323 = bsl_r(t324, t326, t323);
	}
	x27 = t323;
	x28 = t7;
	x29 = x3;
	let mut t327 = live;
	loop {
		let t328 = bits(&t327);
		if t328.count_ones() <= 2 {
			let mut t329 = t328;
			while t329 != 0 {
				let j = t329.trailing_zeros() as usize;
				t329 &= t329 - 1;
				let t330 = words16(x26);
				let mut x26_j: *const u8 = ((t330[32 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8;
				let t331 = words8(x27);
				let mut x27_j: u32 = t331[j];
				let t332 = words8(x28);
				let mut x28_j: u32 = t332[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t333: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t333 = 1u32;
					} else {
						t333 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t333);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t334 = words8(x28);
				t334[j] = x28_j as u32;
				x28 = regs8(t334);
			}
			break;
		}
		let t335 = iota(x29);
		let t336 = clt_r(t335, x27);
		t327 = t327 & t336;
		if !any(&t327) { break; }
		let t337: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t335[r])));
		let t338: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t335[r])));
		let t339 = cat_w(t337, t338);
		let t340 = x26 + t339;
		let t341 = lda_u32(t340, t327);
		let t342 = cne_r(t341, t7);
		let mut t343 = Z8;
		let t344 = t327 & t342;
		let t345 = t327 & !t342;
		{
			t343 = bsl_r(t344, t315, t343);
		}
		{
			t343 = bsl_r(t345, t7, t343);
		}
		let t346 = x28 + t343;
		x28 = bsl_r(t327, t346, x28);
		let t347 = t327 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t348 = i72356638ef934b81(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t348);
	let t349 = ne64(x1, splat64(0u64));
	let t350 = ceq_r(t6, t7);
	let t351 = t349 & t350;
	{
		let t352 = splat(x2);
		let t353 = t352 + x7;
		let t354 = cat_w(lo(x28), Z8);
		x30 = i78af36a2b5e79b49(l, lid0, t351, x1, t353, t354);
		let t355 = x25 & t351;
		if any(&t355) {
			let t356 = x0 + splat64(24u64);
			let t357: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t358 = ldj_u64(|j| (t357[j] as *const u8) as *const u8);
			let t359 = i1cee105e20ee723a(l, lid0, t351, t358);
			let t360 = i3d04a19cad9993a6(l, lid0, t351, x1, x30, t359);
		}
	}
	let t361 = cat_w(lo(x28), Z8);
	let t362 = ie7c9ed67ddbd27fe(l, lid0, splat(u32::MAX), t361);
	let mut t363 = Z8;
	let t364 = !x25;
	if any(&x25) {
		let t365 = x0 + splat64(24u64);
		let t366: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t367 = ldj_u64(|j| (t366[j] as *const u8) as *const u8);
		let t368 = i1cee105e20ee723a(l, lid0, x25, t367);
		let t369: R<8>;
		let t370 = bits(&x25);
		if t370.count_ones() <= 2 {
			let t371 = words16(t368);
			let mut t372 = [0u32; 32];
			let mut t373 = t370;
			while t373 != 0 {
				let j = t373.trailing_zeros() as usize;
				t373 &= t373 - 1;
				let t374 = splat64((t371[32 + j] as u64) << 32 | t371[j] as u64);
				let t375 = i57de9b3acce46712(l, lid0, splat(u32::MAX), t374);
				t372[j] = t375;
			}
			t369 = regs8(t372);
		} else {
			let t376 = i57de9b3acce46712(l, lid0, x25, t368);
			t369 = splat(t376);
		}
		t363 = bsl_r(x25, t369, t363);
	}
	{
		t363 = bsl_r(t364, t7, t363);
	}
	let t377 = t362 + t363;
	x7 = x7 + t377;
	res = i643f860dfec0180b(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn if528e33c089893b0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut R<8>);
	return res;
}

/// `n_add`.
pub(super) unsafe fn if641a39680684fdd(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `cache_next`.
pub(super) unsafe fn if7119c1da252f8a5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo_n(t1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	x2 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = splat_n(28u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo_n(t6);
	let t8 = x0 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	x3 = ldj_u32_n(|j| (t9[j] as *const u8) as *const u8);
	let t10 = splat_n(32u32);
	let t11 = x1 + t10;
	let t12 = splat_n(4u32);
	let t13 = t12 * x2;
	let t14 = splat_n(7u32);
	let t15 = t13 + t14;
	let t16 = splat_n(!7u32);
	let t17 = t15 & t16;
	let t18 = t11 + t17;
	let t19 = splat_n(8u32);
	let t20 = t19 * x3;
	res = t18 + t20;
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn if72cbdec4342f6e2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32, x3: R<8>) -> R<16> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z8; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = i564707fa4b421b4f(l, lid0, live, t2, t12);
	let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z8;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z8;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25 = n32(t19, 0);
		let t26 = if any_n(&t25) { if09668606600aa7b(l, lid0, t25, n32(t24, 0), n32(x8, 0)) } else { Z2 };
		let t27 = n32(t19, 1);
		let t28 = if any_n(&t27) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t27, n32(t24, 1), n32(x8, 1)) } else { Z2 };
		let t29 = n32(t19, 2);
		let t30 = if any_n(&t29) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t29, n32(t24, 2), n32(x8, 2)) } else { Z2 };
		let t31 = n32(t19, 3);
		let t32 = if any_n(&t31) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t31, n32(t24, 3), n32(x8, 3)) } else { Z2 };
		let t33 = j32([t26, t28, t30, t32]);
		let t34 = i4d44ce1c9aa06ea5(l, lid0, t19, x0, &mut (*x1), x4, t33, 2u32);
		let t35: R<8> = lo(t34);
		t17 = bsl_r(t19, t35, t17);
	}
	x12 = t17;
	let t36 = splat(2u32);
	let t37 = t36 * x11;
	let t38 = x7 + t37;
	let t39 = n32(live, 0);
	let t40 = if any_n(&t39) { if09668606600aa7b(l, lid0, t39, n32(t38, 0), n32(x8, 0)) } else { Z2 };
	let t41 = n32(live, 1);
	let t42 = if any_n(&t41) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t41, n32(t38, 1), n32(x8, 1)) } else { Z2 };
	let t43 = n32(live, 2);
	let t44 = if any_n(&t43) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t43, n32(t38, 2), n32(x8, 2)) } else { Z2 };
	let t45 = n32(live, 3);
	let t46 = if any_n(&t45) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t45, n32(t38, 3), n32(x8, 3)) } else { Z2 };
	let t47 = j32([t40, t42, t44, t46]);
	let t48 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x4, t47, 2u32);
	x13 = lo(t48);
	let t49 = t36 * x10;
	x14 = x7 + t49;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t50: R<8> = lo(x15);
	x17 = cat_w(t50, Z8) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t51 = live;
	loop {
		let t52 = clt_r(x19, x13);
		t51 = t51 & t52;
		if !any(&t51) { break; }
		let t53 = x14 + x19;
		let t54 = n32(t51, 0);
		let t55 = if any_n(&t54) { if09668606600aa7b(l, lid0, t54, n32(t53, 0), n32(x8, 0)) } else { Z2 };
		let t56 = n32(t51, 1);
		let t57 = if any_n(&t56) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t56, n32(t53, 1), n32(x8, 1)) } else { Z2 };
		let t58 = n32(t51, 2);
		let t59 = if any_n(&t58) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t58, n32(t53, 2), n32(x8, 2)) } else { Z2 };
		let t60 = n32(t51, 3);
		let t61 = if any_n(&t60) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t60, n32(t53, 3), n32(x8, 3)) } else { Z2 };
		let t62 = j32([t55, t57, t59, t61]);
		x20 = i4d44ce1c9aa06ea5(l, lid0, t51, x0, &mut (*x1), x4, t62, 8u32);
		let t63 = x20 | splat64(x16);
		let t64 = x17 & splat64(!x16);
		x21 = t63 - t64;
		let t65: R<16> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t66 = t65 & x17;
		let t67 = x20 ^ x17;
		let t68 = !t67;
		let t69 = !x21;
		let t70 = t68 & t69;
		let t71 = t66 | t70;
		x22 = splat64(x16) & t71;
		x23 = x13 - x19;
		let t72 = splat(8u32);
		let t73 = cge_r(x23, t72);
		let mut t74 = Z16;
		let t75 = t51 & t73;
		let t76 = t51 & !t73;
		{
			t74 = bsl_w(t75, x22, t74);
		}
		{
			let t77 = t72 * x23;
			let t78: R<8> = lo(t77);
			let t79 = shlv64(splat64(1u64), t78);
			let t80 = t79 - splat64(1u64);
			let t81 = x22 & t80;
			t74 = bsl_w(t76, t81, t74);
		}
		let t82 = i71a6b2096f14a057(l, lid0, t51, t74);
		let t83 = x18 + t82;
		x18 = bsl_r(t51, t83, x18);
		let t84 = t51 & live;
		x19 = x19 + t72;
	}
	x12 = x18;
	let t85 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 16u32);
	let t86: R<8> = R(core::array::from_fn(|r| vshlq_u32(t85[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t87 = splat(15u32);
	x24 = t86 & t87;
	let t88 = splat(1u32);
	let t89 = x10 - t88;
	let t90 = t36 * t89;
	let t91 = x7 + t90;
	let t92 = n32(live, 0);
	let t93 = if any_n(&t92) { if09668606600aa7b(l, lid0, t92, n32(t91, 0), n32(x8, 0)) } else { Z2 };
	let t94 = n32(live, 1);
	let t95 = if any_n(&t94) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t94, n32(t91, 1), n32(x8, 1)) } else { Z2 };
	let t96 = n32(live, 2);
	let t97 = if any_n(&t96) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t96, n32(t91, 2), n32(x8, 2)) } else { Z2 };
	let t98 = n32(live, 3);
	let t99 = if any_n(&t98) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t98, n32(t91, 3), n32(x8, 3)) } else { Z2 };
	let t100 = j32([t93, t95, t97, t99]);
	let t101 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x4, t100, 2u32);
	x25 = lo(t101);
	let t102 = x14 + x25;
	let t103 = x12 * x24;
	let t104 = t102 + t103;
	let t105 = n32(live, 0);
	let t106 = if any_n(&t105) { if09668606600aa7b(l, lid0, t105, n32(t104, 0), n32(x8, 0)) } else { Z2 };
	let t107 = n32(live, 1);
	let t108 = if any_n(&t107) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t107, n32(t104, 1), n32(x8, 1)) } else { Z2 };
	let t109 = n32(live, 2);
	let t110 = if any_n(&t109) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t109, n32(t104, 2), n32(x8, 2)) } else { Z2 };
	let t111 = n32(live, 3);
	let t112 = if any_n(&t111) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t111, n32(t104, 3), n32(x8, 3)) } else { Z2 };
	x26 = j32([t106, t108, t110, t112]);
	let t113 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t114 = i3da65023e93e3119(l, lid0, live, x24);
	res = t113 & t114;
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn if7af9f71947e0ea0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w_n(lo_n(t3), lo_n(t4));
	let t6 = splat64_n(x0b as usize as u64) + t5;
	let t7 = cat_w_n(lo_n(t6), hi_n(t6));
	let t8 = ib58998512709c447(l, lid0, live, t7, x1);
	let t9 = t2 + t8;
	let t10 = addrs_w_n(t9, live);
	res = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn if7e9a9d8c599d6f9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(8u64);
	let t1 = addrs_w_n(t0, live);
	res = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	return res;
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn if8885ae63ed90e7f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = id3e580d9edf3d164(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i95f354e845394004(l, lid0, splat(u32::MAX), x17, t35);
	i635451131549782f(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn if92cded19cb8c3f2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ia844d1631f17b13c(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if997e35f7f32224f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i86af7edfb500cca5(l, lid0, live, x0, x1, x2);
	let t1 = id5833010f269c4c7(l, lid0, live, x0, t0);
	res = i92927a6d26b0b6ca(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn ifa34a76351e5b729(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = ibae9190203e8b5dd(l, lid0, live, x0, x1);
	let t1 = t0 + splat64_n(16u64);
	let t2 = addrs_w_n(t1, live);
	res = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	return res;
}

/// `clif_t_mask`.
pub(super) unsafe fn ifa9cf8877dd303da(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat_n(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64_n(!0u64);
		t2 = bsl_w_n(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<2> = lo_n(t6);
		let t8 = shlv64_n(splat64_n(1u64), t7);
		let t9 = t8 - splat64_n(1u64);
		t2 = bsl_w_n(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn ifbb8f552ae6be899(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	res = lda_u32(t0, live);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_first`.
pub(super) unsafe fn ifbe0c8f5fe315330(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(8u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = x0 + splat64_n(32u64);
	res = i7b5b833e1fc5e787(l, lid0, live, t2, t3, x1);
	return res;
}

