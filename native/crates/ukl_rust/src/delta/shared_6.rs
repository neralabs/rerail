//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_places_items_n`.
pub(super) unsafe fn i646dce5ba055d9fc(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i1defd55ba1c63eef(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = t28 + t29;
		let t31 = t25 * t30;
		let t32: R<8>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = iec923a33b47f9a1a(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `cache_order`.
pub(super) unsafe fn i647c4b3d5d5da9a2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2b: *const u8, x2i: u32) -> R<8> {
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
	res = ib99ecb12005b4e39(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn i647eb3f746dd01d0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<16>; 25] = [Z16; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [R<8>; 8] = [Z8; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z8; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [Z16; 5];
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
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i6faf95624718c2a6(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x16);
	x19 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		let t23 = splat(x21);
		let t24 = clt_r(t23, x19);
		if !any(&t24) { break; }
		x22 = x9.wrapping_add(x21);
		let t25 = iota(x22);
		let t26 = clt_r(t25, x19);
		let mut t27: R<8> = t26;
		if any(&t26) {
			let t28 = i2e6e3deea1f06701(l, lid0, t26, x18);
			let t29: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t30 = t28 + t29;
			let t31: R<8> = lo(t30);
			let t32 = x15 + cat_w(t31, Z8);
			let t33 = lda_u32(t32, t26);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(t33, t34);
			t27 = bsl_r(t26, t35, t27);
		}
		let mut t36 = Z16;
		let t37 = !t27;
		{
			let t38 = cat_w(lo(t25), Z8);
			t36 = bsl_w(t27, t38, t36);
		}
		{
			let t39 = splat64(9223372036854775807u64);
			t36 = bsl_w(t37, t39, t36);
		}
		x23 = t36;
		x23 = i1edbd17857f92c9f(l, lid0, 1u32, x23, x9, x10, arg8);
		let t40 = lt64(x23, x20);
		let mut t41 = Z16;
		let t42 = !t40;
		{
			t41 = bsl_w(t40, x23, t41);
		}
		{
			t41 = bsl_w(t42, x20, t41);
		}
		x20 = t41;
		x21 = x21.wrapping_add(x10);
	}
	let t43 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t43) {
		let t44 = iota(x9);
		let t45 = cne_r(t44, t0);
		let t46 = t43 & t45;
		{
			live = live & !t46;
		}
		let t47 = t43 & live;
		if any(&t47) {
			x26 = splat(4294967295u32);
			let t48: R<8> = lo(x20);
			x27 = i9bf86d3ee66ab536(l, lid0, t47, arg0, arg1, arg2, t48, &mut x24, &mut x25);
			let t49 = words8(t47);
			for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t50 = words8(t47);
			for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t51 = iota(0u32);
			let t52 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 136));
			let t53 = words8(t47);
			for j in 0..32 { if t53[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t54 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t54[j] as usize * 136));
			let t55 = words8(t47);
			for j in 0..32 { if t55[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t56 = splat64(0u64);
			let t57 = words8(t51);
			stj_u64(t47, t56, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t57[j] as usize * 136));
			let t58 = splat(if 0i32 != 0 { 1 } else { 0 });
			let t59 = words8(t51);
			stj_u8(t47, t58, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t59[j] as usize * 136));
			let t60 = splat(0i32 as u32);
			let t61 = words8(t51);
			stj_u32(t47, t60, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t61[j] as usize * 136));
			let t62 = x28.as_mut_ptr() as *const u8;
			let t63 = i478cd99a5092fe7b(l, lid0, t47, &mut x24, t62, 0u32, x27, &mut x26);
			let t64 = x15 + splat64(328u64);
			let t65: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(328u64 as u64 as usize));
			sta_u32(t64, t47, t63);
			let t66 = x15 + splat64(320u64);
			let t67: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(320u64 as u64 as usize));
			let t68 = cat_w(lo(x26), Z8);
			sta_u64(t66, t47, t68);
			let t69 = x15 + splat64(332u64);
			let t70: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(332u64 as u64 as usize));
			sta_u32(t69, t47, x25);
			let t71 = x15 + splat64(344u64);
			let t72: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t71, t47, x24[21]);
			live = live & !t47;
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t73 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			x29[t73] = bsl_r(live, t0, x29[t73]);
			let t74 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			let t75 = splat(x31);
			let t76 = clt_r(t75, x19);
			let t77 = t76 & live;
			if !any(&t77) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t78 = iota(x32);
				let t79 = clt_r(t78, x19);
				let mut t80 = Z8;
				let t81 = live & t79;
				let t82 = live & !t79;
				if any(&t81) {
					let t83 = i2e6e3deea1f06701(l, lid0, t81, x18);
					let t84: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t85 = t83 + t84;
					let t86: R<8> = lo(t85);
					let t87 = x15 + cat_w(t86, Z8);
					let t88 = lda_u32(t87, t81);
					t80 = bsl_r(t81, t88, t80);
				}
				{
					t80 = bsl_r(t82, t0, t80);
				}
				x34 = t80;
				let t89 = i3ebf1609fc7aaec5(l, lid0, live, x34, x9, x10, arg8);
				let t90 = iota(0u32);
				let t91 = ix_on(live, t90);
				x35_0 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t91, 8);
				let t92 = ix_on(live, t90);
				x35_4 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
				let t93 = clt_r(t78, x19);
				let t94 = live & t93;
				{
					let t95 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t96 = x29[t95] + x35_0;
					let t97 = i2e6e3deea1f06701(l, lid0, t94, x18);
					let t98: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t99 = t97 + t98;
					let t100: R<8> = lo(t99);
					let t101 = x15 + cat_w(t100, Z8);
					sta_u32(t101, t94, t96);
				}
				let t102 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t103 = x29[t102] + x35_4;
				x29[t102] = bsl_r(live, t103, x29[t102]);
				let t104 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t105 = iota(x9);
		let t106 = ceq_r(t105, t0);
		let t107 = live & t106;
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t108 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t109 = ceq_r(x29[t108], t0);
				let mut t110 = Z8;
				let t111 = t107 & t109;
				let t112 = t107 & !t109;
				{
					t110 = bsl_r(t111, t0, t110);
				}
				if any(&t112) {
					let t113: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					let t114 = splat64(arg0 as usize as u64);
					let t115 = splat(t113);
					let t116 = i14dcb7a8e787edf1(l, lid0, t112, t114, t115);
					let t117 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t118 = ic48c7e3fafdc96e4(l, lid0, t112, t116, x29[t117]);
					t110 = bsl_r(t112, t118, t110);
				}
				x38 = t110;
				let t119 = bits(&t107);
				if t119 != 0 {
				    let j = 31 - t119.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t120 = splat(4294967295u32);
				let t121 = ceq_r(x38, t120);
				let mut t122 = Z8;
				let t123 = t107 & t121;
				let t124 = t107 & !t121;
				{
					t122 = bsl_r(t123, t120, t122);
				}
				{
					let t125 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t126 = x38 + x29[t125];
					t122 = bsl_r(t124, t126, t122);
				}
				let t127 = x15 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64);
				let t128: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as u64 as usize));
				sta_u32(t127, t107, t122);
				let t129 = ceq_r(x38, t120);
				let mut t130 = Z8;
				let t131 = t107 & t129;
				let t132 = t107 & !t129;
				{
					t130 = bsl_r(t131, t0, t130);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = bsl_r(t132, x29[t133], t130);
				}
				x36 = x36 + t130;
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = x15 + splat64(336u64);
			let t136: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(336u64 as u64 as usize));
			let t137 = cat_w(lo(x36), Z8);
			sta_u64(t135, t107, t137);
		}
		i69f5de72baf24582(l, lid0, live);
		x39 = x9;
		let mut t138 = live;
		loop {
			let t139 = iota(x39);
			let t140 = clt_r(t139, x19);
			t138 = t138 & t140;
			if !any(&t138) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: R<8>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142 = i2e6e3deea1f06701(l, lid0, t138, x18);
					let t143: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t144 = t142 + t143;
					let t145: R<8> = lo(t144);
					let t146 = x15 + cat_w(t145, Z8);
					let t147 = lda_u32(t146, t138);
					let t148 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = t148 + t147;
				}
				let t149 = i2e6e3deea1f06701(l, lid0, t138, x18);
				let t150: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t151 = t149 + t150;
				let t152: R<8> = lo(t151);
				let t153 = x15 + cat_w(t152, Z8);
				sta_u32(t153, t138, t141);
				let t154 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t155 = t138 & live;
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `k0_item`.
pub(super) unsafe fn i64b6f5e169c0a942(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<8>, x4b: *const u8, x4i: u32, x5: &mut R<8>) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = id82e3f7ba45cd0d0(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = ib831eafee33f462d(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id82e3f7ba45cd0d0(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	let t7 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t8 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z8;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<8> = lo(t18);
	let t20 = x6 + cat_w(t19, Z8);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t22 = i2bdd7fc62ab67cc4(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t23 = words8(live);
	for j in 0..32 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = i7ef0feefc5d3b337(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words8(t25);
	stj_u64(live, t24, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = x6 + splat64(384u64);
	let t28: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), Z8);
	let t31 = words8(t25);
	stj_u64(live, t30, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = x6 + splat64(388u64);
	let t33: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), Z8);
	let t36 = words8(t25);
	stj_u64(live, t35, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = x6 + splat64(392u64);
	let t38: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), Z8);
	let t41 = words8(t25);
	stj_u64(live, t40, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t43 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t44 = t9 * t43;
	let t45 = t42 + t44;
	let t46 = t12 * x3;
	let t47 = splat(1u32);
	let t48 = t46 + t47;
	let t49 = t16 * t48;
	let t50 = t45 + t49;
	let t51: R<8> = lo(t50);
	let t52 = x6 + cat_w(t51, Z8);
	res = lda_u32(t52, live);
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i65bb99cd0f5d924d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>) -> R<8> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = iffcfced099be1765(l, lid0, live, x0);
	let t0 = Z8;
	let t1 = ceq_r(x4, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia0a69ccfe68ba14e(l, lid0, live, x0);
	let t3 = ic9ddc0b6c1855667(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = x4 - t4;
	x6 = t3 & t5;
	't6: loop {
		if !true { break; }
		let t7 = splat(4u32);
		let t8 = t7 * x6;
		let t9 = x5 + t8;
		let t10: R<8> = lo(t9);
		let t11 = x0 + cat_w(t10, Z8);
		x7 = lda_u32(t11, live);
		let t12 = ceq_r(x7, t0);
		let t13 = t12 & live;
		if any(&t13) {
			res = splat(4294967295u32);
			return res;
		}
		let t14 = i8b2be08ef94351e1(l, lid0, live, x0, x7, x1, x2, x3);
		let t15 = t14 & live;
		if any(&t15) {
			res = x7;
			return res;
		}
		let t16 = x6 + t4;
		let t17 = x4 - t4;
		x6 = t16 & t17;
	}
	res
}

/// `blob_find`.
pub(super) unsafe fn i66a74e16a4acd5e5(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: &mut [R<16>; 4], x3b: *const u8, x3i: u32) -> R<8> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: R<8> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i8d9a87fda95932f7(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z8;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = ie5b13a7fdd4a6bc4(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = ie5b13a7fdd4a6bc4(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<8> = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(arg0 as usize as u64);
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = ie5b13a7fdd4a6bc4(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(arg0 as usize as u64);
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = ie5b13a7fdd4a6bc4(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = live & !t24;
		}
		let t43 = t8 & live;
		let t44: R<8> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t45: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t46;
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i8d9a87fda95932f7(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = t8 & live;
	}
	if any(&live) {
		let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i66fa4e35146d4a88(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z8; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z16; 6];
	let mut live = k;
	let mut res = Z8;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ib4bdd4627174fc5d(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z8;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<8> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i4d19d0b713370abe(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = t7 & live;
		if any(&t8) {
			let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i9d629a2c63ae4274(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = icd6e635f34d0715f(l, lid0, live, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<8> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = live & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z8) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<8> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i9ca70abf4755cbd7(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<8> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `cache_find`.
pub(super) unsafe fn i677c37294be3a55d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>) -> R<8> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = iffcfced099be1765(l, lid0, live, x0);
	let t0 = Z8;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ia0a69ccfe68ba14e(l, lid0, live, x0);
		let t4 = ic9ddc0b6c1855667(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = x4 - t5;
		x6 = t4 & t6;
		let mut t7 = live;
		loop {
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = t7 & t8;
			if !any(&t7) { break; }
			let t9 = splat(4u32);
			let t10 = t9 * x6;
			let t11 = x5 + t10;
			let t12: R<8> = lo(t11);
			let t13 = x0 + cat_w(t12, Z8);
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = t7 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t7 & live;
			if any(&t17) {
				let t18 = iaf2b7f756e0eeed2(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = t17 & t18;
				{
					res = bsl_r(t19, x7, res);
					live = live & !t19;
				}
			}
			let t20 = t7 & live;
			let t21 = x6 + t5;
			let t22 = x4 - t5;
			x6 = t21 & t22;
			t7 = t7 & live;
		}
	}
	res
}

/// `clif_rows_width`.
pub(super) unsafe fn i67a970fc84ba9e1e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<8> {
	let mut x4: u32 = 0;
	let mut x6 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat(x4);
	x5 = i2611d476ee2d1e54(l, lid0, live, x0, x3, t0);
	let t1 = x0 + x5;
	x6 = lda_u32(t1, live);
	res = x6;
	return res;
}

/// `phase_freeze`.
pub(super) unsafe fn i67f4ae80ef405d75(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i634b67ef59769b9f(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = t3 + splat64(48u64);
	let t5 = lda_u8(t4, live);
	let t6 = if446495c980f9979(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	i8cf9356399d9f291(l, lid0, live, x1, t0, t5, t9);
	let t10 = ia7b2768d9569428b(l, lid0, live, x1);
	let t11 = Z8;
	i8cf9356399d9f291(l, lid0, live, x1, t10, t11, t11);
	let t12 = i8c5794eed8137f93(l, lid0, live, x1);
	i8cf9356399d9f291(l, lid0, live, x1, t12, t11, t11);
}

/// `rr_lang_name`.
pub(super) unsafe fn i686cc659cedf39ca(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [Z8; 6];
	let mut x6_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = t2 * x2;
	let t4 = splat(336u32);
	x4 = t4 + t3;
	let t5 = t2 * x3;
	x5 = x4 + t5;
	x6_0 = splat64((0usize as *const u8) as usize as u64);
	let t6 = addrs_w(x6_0, live);
	let t7 = Z8;
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = Z8;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13 = splat(1u32);
		let t14 = x1 - t13;
		let t15 = t2 * t14;
		let t16 = x4 + t15;
		let t17: R<8> = lo(t16);
		let t18 = x0 + cat_w(t17, Z8);
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = x5 + t10;
	let t20 = t2 * x1;
	let t21 = x4 + t20;
	let t22: R<8> = lo(t21);
	let t23 = x0 + cat_w(t22, Z8);
	let t24 = lda_u32(t23, live);
	x6_12 = x5 + t24;
	x6_16 = 0i32 != 0;
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn i690b0cfcc6d517ef(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3869badf4e4e934a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `runs_sign`.
pub(super) unsafe fn i692add01555605f3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<8> = lo(t3);
	let t5 = t1 + cat_w(t4, Z8);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i693936ebc1b6e442(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64, x2: R<16>, x3: R<16>) -> R<16> {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z16; 6];
	let mut live = k;
	let mut res = Z16;
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i693e3b88f5681bfc(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z8;
	let t5 = splat(x1);
	let t6 = if89a68afe26cb527(l, lid0, live, t3, t4, t5);
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i69479aa2f49e2043(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = live & t33;
		if any(&t34) {
			i9b4960f545ac5fef(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			ie0030a961c9d36e2(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = t37 * t38;
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = i208733703cf6c2c5(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			i254340e4809c60ae(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i69f5de72baf24582(l: &Launch, lid0: u32, k: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `phase_parts`.
pub(super) unsafe fn i6a8b517df4245125(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<16>, x4: R<8>) {
	let mut x6 = [[0u8; 48]; 32];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z8; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = if310d3620c6b14ea(l, lid0, live, x1b, x1i, x4);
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
	let t8 = words8(live);
	for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = iae75badfc732159c(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words8(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = i819eb0c02a2d5dff(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = i819eb0c02a2d5dff(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = t11 - t12;
	let t14 = words8(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), Z8);
	let t16 = words8(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), Z8);
	let t18 = words8(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), Z8);
	let t20 = words8(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), Z8);
	let t22 = words8(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t23 = ia7b2768d9569428b(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t24, 48);
		i801573016e8a5ee4(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i6ae3be6a423bb829(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i9ca70abf4755cbd7(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_t_ld`.
pub(super) unsafe fn i6b6a5ac38f437ec8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = lo(x1);
	let t1: R<8> = lo(x2);
	let t2 = cat_w(t0, Z8) + cat_w(t1, Z8);
	x4 = i8340bdf82868be66(l, lid0, live, x0, t2, x3);
	let t3: R<16>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i4fd259b310b6c096(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `phase_open`.
pub(super) unsafe fn i6bdb2167b1017e1d(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [R<8>; 16] = [Z8; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [Z8; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	x7 = i52a33c8f4bf24118(l, lid0, live, x1b, x1i);
	x8 = if641a39680684fdd(l, lid0, live, x1b, x1i);
	x9 = x7 - x8;
	x11 = 0u32;
	loop {
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(32u32.wrapping_add(x11) as u64);
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = Z8;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t32, 40);
	let t34 = t33 + splat64(48u64);
	let t35 = lda_u8(t34, live);
	x14 = i4b07a61ca95fd312(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = Z8;
	x15 = ib1ec464f49873547(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = id3d2dcdc36cc2ae6(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = t40 | t41;
	let t43 = ceq_r(x16, t39);
	let t44 = t42 | t43;
	let t45 = live & t44;
	{
		live = live & !t45;
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = t48 & live;
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t52, 40);
			let t54 = id5833010f269c4c7(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t60, 40);
			let t62 = i14dcb7a8e787edf1(l, lid0, live, t59, t61);
			let t63 = t62 + splat64(336u64);
			let t64 = lda_u64(t63, live);
			let t65: R<8> = lo(t64);
			i0fc864fbecaacd45(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = i4beaff460365082e(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i3ffdca4c6791deb8(l, lid0, live, x2, arg5, 1u32, x14, t68, 1i32 != 0);
		let t70 = !t69;
		let t71 = live & !t70;
		let mut t72: R<8> = t70;
		if any(&t71) {
			let t73 = i3ffdca4c6791deb8(l, lid0, t71, x2, arg5, 1u32, x15, t37, 0i32 != 0);
			let t74 = !t73;
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = live & !t72;
		let mut t76: R<8> = t72;
		if any(&t75) {
			let t77 = i3ffdca4c6791deb8(l, lid0, t75, x2, arg5, 1u32, x16, t37, 0i32 != 0);
			let t78 = !t77;
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = live & t76;
		{
			live = live & !t79;
		}
		if any(&live) {
			let t80 = ie56a721805a039a4(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = !t80;
			let t82 = live & !t81;
			let mut t83: R<8> = t81;
			if any(&t82) {
				let t84 = ie56a721805a039a4(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = !t84;
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = live & t83;
			{
				live = live & !t86;
			}
			if any(&live) {
				let t87 = x2 + splat64(320u64);
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = x2 + splat64(328u64);
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = x2 + splat64(332u64);
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = x2 + splat64(336u64);
				let t94 = cat_w(lo(x14), Z8);
				sta_u64(t93, live, t94);
				let t95 = x2 + splat64(344u64);
				let t96 = cat_w(lo(x15), Z8);
				sta_u64(t95, live, t96);
				let t97 = x2 + splat64(352u64);
				let t98 = cat_w(lo(x16), Z8);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					let t99 = x2 + splat64(x18 as u64);
					sta_u32(t99, live, t37);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
					let t102 = t101 + splat64(x19 as u64);
					let t103 = lda_u32(t102, live);
					let t104 = x2 + splat64(424u32.wrapping_add(x19) as u64);
					sta_u32(t104, live, t103);
					x19 = x19.wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32(x3b.wrapping_add(32u64 as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), Z8);
				let t109 = i8f193d3a8e64f642(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn i6bdc79a8fd69021b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<16> {
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	x3 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i113c7bc341762bfa(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i3da65023e93e3119(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `cache_sizes`.
pub(super) unsafe fn i6bf253ec6ebf54c4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = Z8;
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z8;
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w(t7, t8);
	let t10 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w(lo(t10), hi(t10));
	res = ib99ecb12005b4e39(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `k0_put`.
pub(super) unsafe fn i6ca2dbef85233c18(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32, x2: R<16>) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11 = i58a65e486f1ac2bd(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = t10 & t13;
			if !any(&t10) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 136);
			let t18 = x2 + splat64((x3 as u64).wrapping_mul(8u64));
			let t19 = lda_u64(t18, t10);
			ic3475f98e8ec8a03(l, lid0, t10, t15, t17, x3, t19);
			let t20 = t10 & live;
			let t21 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t26, 136);
		i60a6117cd69cc18e(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = t29 + t31;
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = t35 + t37;
	let t39 = words8(t0);
	stj_u32(live, t38, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `phase_digests`.
pub(super) unsafe fn i6d724a9d46288502(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: u32, x5: u32, arg8_x6: *const u8) {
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
			let t20 = ia9d437af8c63e0d2(l, lid0, x11, x0b, x0i, t19);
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

/// `semi_flipped`.
pub(super) unsafe fn i6df89fc7deaf969f(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<8>, x5: &mut R<16>) -> R<8> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = i1de6765a1ff50949(l, lid0, live, t2, t3, x4);
	let t5 = !t4;
	let t6 = live & !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = i1de6765a1ff50949(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = ie5b13a7fdd4a6bc4(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0]);
		let t17 = i3e9a5fc5dfa110d9(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0]);
		let t18 = !t17;
		let t19 = live & t18;
		let mut t20: R<8> = t18;
		if any(&t19) {
			let t21 = icae88bbb04de36cd(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `order_open_items_n`.
pub(super) unsafe fn i6df8e648c22ad113(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_120 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z8;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z8;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i6e2652f225d72dc8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z8; 3];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat(24u32);
		x14 = ia844d1631f17b13c(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = i03dff7decfc8a3fc(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = i52a33c8f4bf24118(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			i440fe0897eeb06f2(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = live & !t36;
		if any(&t48) {
			let t49 = i208733703cf6c2c5(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = id1f5f874e7209430(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = if446495c980f9979(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = if641a39680684fdd(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = t61 * t62;
			let t64 = x9 - x14;
			i10f894a50368fb66(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `src_place`.
pub(super) unsafe fn i6ecbb84a4aa4a072(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>, x3: R<8>, x4: R<8>, x5: R<8>) -> R<8> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z8; 10];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<8> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<8> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<8> = lo(t7);
	let t9 = x1 + cat_w(t8, Z8);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z8;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z8;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z8;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<8> = lo(t33);
				let t35 = x1 + cat_w(t34, Z8);
				let t36 = lda_u32(t35, t29);
				let t37 = i5e62c70005c1a4f8(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `order_passes_inner`.
pub(super) unsafe fn i6f0176f7a8b316ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x11 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t15, 128);
		let t17 = i70a70f85dff2cd85(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t18 = i37f58540a19f5c26(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		iadb1507136022832(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i6f678c3d83f89a3e(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i52a33c8f4bf24118(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = id97c268fb67d6501(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i4beaff460365082e(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = if641a39680684fdd(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = id97c268fb67d6501(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i6f87f41d98fb1ad6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	i933f3ac571183a37(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i9f4b759c72a7bdff(l, lid0, live, t2, x1, x2);
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i6faf95624718c2a6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i700d47f79ac74ad4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i2b3c891a1ebf2e24(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = i564707fa4b421b4f(l, lid0, live, t0, t2);
	return res;
}

/// `ord_a0`.
pub(super) unsafe fn i70a70f85dff2cd85(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i197cfc02a2d88f23(l, lid0, live, t2);
	let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z8;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z8;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `order_rank_inner`.
pub(super) unsafe fn i70b51b84676a7ea0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x11 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie9a57a23f1c271f6(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t15, 128);
		let t17 = t16 + x9;
		let t18 = i70a70f85dff2cd85(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		let t21 = ied2292aa60f6324f(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t20, x9);
		let t22 = splat(4u32);
		let t23 = t22 * t21;
		let t24 = t18 + t23;
		let t25: R<8> = lo(t24);
		let t26 = x11 + cat_w(t25, Z8);
		sta_u32(t26, live, t17);
	}
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i71a6b2096f14a057(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8])))))));
	return res;
}

/// `src_arity`.
#[inline]
pub(super) unsafe fn i71ffb251c0d53f84(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i72356638ef934b81(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z8;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4e60fd31b221e142(l, lid0, live, x0);
		return res;
	}
	x7 = i4e60fd31b221e142(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z8;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i69f5de72baf24582(l, lid0, live);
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
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<8>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z8;
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(32u32);
	}
	x10 = i4e60fd31b221e142(l, lid0, live, x8);
	i69f5de72baf24582(l, lid0, live);
	res = x10;
	return res;
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn i729803cf1fbf4178(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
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

/// `consolidate_xpasses_again_inner`.
pub(super) unsafe fn i72d34923dc12be61(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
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
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i1af1bc616ffec9dc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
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
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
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
								let t28 = i165b518729c8f046(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i165b518729c8f046(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_place_inner`.
pub(super) unsafe fn i730a84cb2e4da9cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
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
	let t16 = ie5864b40441d90c9(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i159e372223df2191(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `merge_sort_inner`.
pub(super) unsafe fn i733a9cec8fa0caaf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [Z8; 3];
	let [mut x12, mut x11_0] = [Z16; 2];
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t23 = addrs_w(x12, live);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i756c8ca7b1079e93(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat(4u32);
		let t28 = t27 * t26;
		let t29 = x11_16 + t28;
		let t30: R<8> = lo(t29);
		let t31 = x11_0 + cat_w(t30, Z8);
		sta_u32(t31, live, x9);
	}
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn i73a590c1bd055c9b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn i73bdc2327cdcd1a9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z8; 3];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat(24u32);
		x14 = ia844d1631f17b13c(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = i03dff7decfc8a3fc(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = i52a33c8f4bf24118(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			i440fe0897eeb06f2(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = live & !t36;
		if any(&t48) {
			let t49 = i208733703cf6c2c5(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = id1f5f874e7209430(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = if446495c980f9979(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = if641a39680684fdd(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = t61 * t62;
			let t64 = x9 - x14;
			i10f894a50368fb66(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i740e1b99fa52302b(l: &Launch, lid0: u32, x0: R<16>, x1: u32) -> R<16> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0: R<8> = lo(x0);
	x2 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<8> = lo(t1);
	x3 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<8> = lo(x3);
	let t4 = shl64(cat_w(t3, Z8), 32u64 as u32);
	let t5: R<8> = lo(x2);
	res = t4 | cat_w(t5, Z8);
	return res;
}

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn i742a6fbb71dc18e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i7469af87aa06a584(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn i7459d2a85eb4ec94(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = lo(x0) & t1;
	let t3 = splat64(0u64) - cat_w(t2, Z8);
	res = t0 ^ t3;
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i7469af87aa06a584(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `names_of`.
pub(super) unsafe fn i7521bab7a73da253(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = Z8;
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = ia06d7e7037d79df0(l, lid0, live, x0, x1);
	let t0 = i184d4abef49fb8ac(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<8> = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<8> = t16;
		if any(&t17) {
			let t19 = i56c6989295ba56ba(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = if121d2d3b7a6e2ad(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn i7523879db9252f41(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut x5: [R<8>; 4] = [Z8; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [Z8; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = iffcfced099be1765(l, lid0, live, x0);
	x3 = ia0a69ccfe68ba14e(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t4 = ic2937619303d0943(l, lid0, live, x0, x1, x6);
		let t5 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t7: R<8> = lo(x1);
	let t8 = x0 + cat_w(t7, Z8);
	let t9 = lda_u32(t8, live);
	let t10 = i8e82bd6ab4307d1b(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = x2 - t11;
	x7 = t10 & t12;
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words16(x0);
				let mut x0_j: *const u8 = ((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8;
				let t17 = words8(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words8(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words8(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((x0_j.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2_j.wrapping_sub(1u32);
				}
				let mut t20 = words8(x7);
				t20[j] = x7_j as u32;
				x7 = regs8(t20);
			}
			break;
		}
		let t21 = t0 * x7;
		let t22 = x3 + t21;
		let t23: R<8> = lo(t22);
		let t24 = x0 + cat_w(t23, Z8);
		let t25 = lda_u32(t24, t13);
		let t26 = Z8;
		let t27 = cne_r(t25, t26);
		t13 = t13 & t27;
		if !any(&t13) { break; }
		let t28 = x7 + t11;
		let t29 = x2 - t11;
		let t30 = t28 & t29;
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = t0 * x7;
	let t32 = x3 + t31;
	let t33: R<8> = lo(t32);
	let t34 = x0 + cat_w(t33, Z8);
	sta_u32(t34, live, x1);
	let t35 = x0 + splat64(368u64);
	let t36 = lda_u64(t35, live);
	let t37 = t36 + splat64(1u64);
	let t38 = x0 + splat64(368u64);
	sta_u64(t38, live, t37);
}

/// `src_rank`.
pub(super) unsafe fn i756c8ca7b1079e93(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<8> = t10;
		if any(&t11) {
			let t13 = i5e62c70005c1a4f8(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z8;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z8;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn i7594e692bdd6a232(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words8(t0);
		stj_u8(live, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat(0u8 as u32);
		return res;
	}
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 24);
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat(1u32);
	let t15 = t12 + t14;
	let t16 = words8(t0);
	stj_u32(live, t15, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: R<8> = lo(t13);
	let t18 = t10 + cat_w(t17, Z8);
	res = lda_u8(t18, live);
	return res;
}

/// `text_same`.
pub(super) unsafe fn i7685b14c3dcdcb98(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<8> {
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
		x4 = id602fc4e95d9387c(l, lid0, t2, t9);
		let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40))));
		let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = id602fc4e95d9387c(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = t2 & t15;
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = live & !t16;
		}
		let t18 = t2 & live;
		if any(&t18) {
			let t19 = splat(0i32 as u32);
			let t20: R<8> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r]))));
			let t21 = t18 & t20;
			{
				let t22 = splat((-1i32) as u32);
				let t23 = ceq_r(x4, t22);
				res = bsl_r(t21, t23, res);
				live = live & !t21;
			}
		}
		let t24 = t2 & live;
		t2 = t2 & live;
	}
	res
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn i768c22217a71fbf4(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<8>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i71ffb251c0d53f84(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i76d26fff77c279d6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i76d9df8845de5692(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut x3 = Z8;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		return;
	}
	ie236cdb1b11211de(l, lid0, live, x0);
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t2 = x0 + splat64(18768u64);
	let t3: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t4: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t5 = cat_w(t3, t4);
	let t6 = t2 + t5;
	let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64((-1i64) as u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(56u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(18768u64);
	let t16: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t17: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t18 = cat_w(t16, t17);
	let t19 = t15 + t18;
	let t20 = t19 + splat64(0u64.wrapping_mul(8u64));
	sta_u64(t20, live, x1);
	let t21 = x0 + splat64(18768u64);
	let t22: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = t25 + splat64(1u64.wrapping_mul(8u64));
	sta_u64(t26, live, x2);
	let t27 = x0 + splat64(64u64);
	let t28 = lda_u64(t27, live);
	let t29 = x2 * x2;
	let t30 = t28 + t29;
	sta_u64(t27, live, t30);
}

/// `sk_vput`.
pub(super) unsafe fn i78af36a2b5e79b49(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, mut x1: R<8>, mut x2: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<8> = lo(t2);
		let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6: R<8> = lo(t5);
		let t7 = x0 + cat_w(t6, Z8);
		sta_u8(t7, t0, t4);
		let t8 = t0 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	let t10: R<8> = lo(x2);
	let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i78befe928bc08381(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i700d47f79ac74ad4(l, lid0, live, x0, x1, x2);
	let t0 = ie530d78a08188aed(l, lid0, live, x0, x1, x2);
	let t1 = i520caa401f923901(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = i564707fa4b421b4f(l, lid0, live, t1, t3);
	return res;
}

