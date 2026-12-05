//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rows_init`.
pub(super) unsafe fn ib1aa4692930c7f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i44cba45c1a449cc7(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn ib1b4905456d0599e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let [mut x22, mut x24, mut x26] = [Z2; 3];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 7u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(7u32);
			let t34 = t28 - t33;
			let t35 = splat(x20);
			let t36 = t34 + t35;
			let t37 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t36);
			let t38: R<4>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[2]);
			}
			t38 = regs4(t40);
			let t44: R<2>;
			let t45 = bits(&t20);
			let t46 = words4(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = regs2(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x22, t52);
			let mut t54 = Z2;
			let t55 = t20 & t53;
			let t56 = t20 & !t53;
			{
				t54 = bsl_r(t55, t18, t54);
			}
			{
				t54 = bsl_r(t56, x22, t54);
			}
			let t57: u32;
			if ((x20) == (6u32)) {
				t57 = 6u32;
			} else {
				t57 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
			}
			let t58 = bits(&t20);
			if t58 != 0 {
			    let j = 31 - t58.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(words2(t54)[j]);
			}
			let t59 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t60: R<2>;
		let t61 = bits(&t20);
		let mut t62 = [0u32; 8];
		let mut t63 = t61;
		while t63 != 0 {
			let j = t63.trailing_zeros() as usize;
			t63 &= t63 - 1;
			let t64 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
			t62[j] = t64;
		}
		t60 = regs2(t62);
		let t65 = splat(28u32);
		let t66 = t60 - t65;
		let t67 = splat(7u32);
		let t68 = t66 + t67;
		let t69 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t68);
		let t70: R<4>;
		let t71 = bits(&t20);
		let mut t72 = [0u32; 16];
		let mut t73 = t71;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t69.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t75 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t74);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
			t72[8 + j] = vgetq_lane_u32::<0>(t75[2]);
		}
		t70 = regs4(t72);
		let t76: R<2>;
		let t77 = bits(&t20);
		let t78 = words4(t70);
		let mut t79 = [0u32; 8];
		let mut t80 = t77;
		while t80 != 0 {
			let j = t80.trailing_zeros() as usize;
			t80 &= t80 - 1;
			let t81: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t82: *const u8 = ((t69.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t83 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t81, t82, (t78[8 + j] as u64) << 32 | t78[j] as u64);
			t79[j] = vgetq_lane_u32::<0>(t83[0]);
		}
		t76 = regs2(t79);
		x24 = t76;
		let t84 = splat(4294967295u32);
		let t85 = ceq_r(x24, t84);
		let mut t86 = Z2;
		let t87 = t20 & t85;
		let t88 = t20 & !t85;
		{
			t86 = bsl_r(t87, t18, t86);
		}
		{
			t86 = bsl_r(t88, x24, t86);
		}
		let t89 = bits(&t20);
		if t89 != 0 {
		    let j = 31 - t89.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(words2(t86)[j]);
		}
	}
	let t90 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x26 = t18;
	x27 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x28 = x9;
	loop {
		let t91 = iota(x28);
		let t92 = splat(x27);
		let t93 = clt_r(t91, t92);
		if !all(&t93) { break; }
		let t94 = i741d2d3e57ad0b95(l, lid0, splat(u32::MAX), t90.as_ptr(), x28);
		let mut t95 = Z2;
		let t96 = !t94;
		{
			let t97 = splat(1u32);
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t18, t95);
		}
		x26 = x26 + t95;
		x28 = x28.wrapping_add(x10);
	}
	let mut t98 = live;
	loop {
		let t99 = iota(x28);
		let t100 = splat(x27);
		let t101 = clt_r(t99, t100);
		t98 = t98 & t101;
		if !any(&t98) { break; }
		let t102: R<2>;
		let t103 = bits(&t98);
		if t103.count_ones() <= 2 {
			let mut t104 = [0u32; 8];
			let mut t105 = t103;
			while t105 != 0 {
				let j = t105.trailing_zeros() as usize;
				t105 &= t105 - 1;
				let t106 = iec229073dafd6695(l, lid0, t90.as_ptr(), x28.wrapping_add(j as u32));
				t104[j] = vgetq_lane_u32::<0>(t106[0]);
			}
			t102 = regs2(t104);
		} else {
			t102 = i741d2d3e57ad0b95(l, lid0, t98, t90.as_ptr(), x28);
		}
		let mut t107 = Z2;
		let t108 = t98 & t102;
		let t109 = t98 & !t102;
		{
			let t110 = splat(1u32);
			t107 = bsl_r(t108, t110, t107);
		}
		{
			t107 = bsl_r(t109, t18, t107);
		}
		let t111 = x26 + t107;
		x26 = bsl_r(t98, t111, x26);
		let t112 = t98 & live;
		x28 = x28.wrapping_add(x10);
	}
	let t113 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x26, x9, x10, arg8);
	x26 = splat(t113);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t114 = ceq_r(t17, t18);
		let t115 = live & t114;
		{
			let t116 = bits(&t115);
			if t116 != 0 {
			    let j = 31 - t116.leading_zeros() as usize;
			    (x15.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x26)[j]);
			}
		}
	}
}

/// `wv_xval`.
pub(super) unsafe fn ib1b6c33306a322c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<2> = lo(x1);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = if5e8a11ce13a0bf1(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
		let t21: R<4>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x1);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t21 = regs4(t25);
		} else {
			t21 = i4cd05dd80ba711de(l, lid0, t10, t20, x1);
		}
		t8 = bsl_w(t10, t21, t8);
	}
	res = t8;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib1e2701c2bff8491(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i28cd41d04e698da9(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `st_counted`.
pub(super) unsafe fn ib20786128e90e4c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(16777216u32);
	let t6 = t4 & t5;
	let t7 = Z2;
	res = cne_r(t6, t7);
	return res;
}

/// `probe_past`.
pub(super) unsafe fn ib2141d2c6c0cdd56(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = i12dd8b8c50acfd93(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = bsl_r(t4, t11, t5);
	}
	res = t5;
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn ib21e0ffb7250be39(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		let mut t21: R<2> = t20;
		if any(&t20) {
			let t22 = iota(x21);
			let t23 = splat(x15_44);
			let t24 = clt_r(t22, t23);
			t21 = bsl_r(t20, t24, t21);
		}
		let mut t25 = Z2;
		let t26 = !t21;
		if any(&t21) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t21) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t21, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t21, t27, t25);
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

/// `drop_parts_header_items_inner`.
pub(super) unsafe fn ib22f56fa725050eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8e80a719c2a1b05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e80a719c2a1b05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_ours`.
pub(super) unsafe fn ib23290c7d4749a89(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i3440cf059c1b5924(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(t16);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = i72803df6c5acb82f(l, lid0, live, t23, t16, t24);
		}
		x6 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<2>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = words2(x6);
				let mut t29 = [0u32; 8];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i8651d39cc92f5b48(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = regs2(t29);
			} else {
				t26 = i17e9c53fa921bb74(l, lid0, live, x0, x6);
			}
			let t32 = splat(x5);
			t25 = cne_r(t26, t32);
		}
		let t33 = live & !t25;
		let mut t34: R<2> = t25;
		if any(&t33) {
			let t35: R<2>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = regs2(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i3440cf059c1b5924(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = words2(t42);
				let mut t46 = [0u32; 8];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = if025995964fe273d(l, lid0, splat(u32::MAX), x0, x1, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = regs2(t46);
			} else {
				t43 = iedf2c6513a059b9b(l, lid0, t33, x0, x1, t42);
			}
			let t49 = !t43;
			t34 = bsl_r(t33, t49, t34);
		}
		let t50 = live & t34;
		{
			res = bsl_r(t50, t6, res);
			live = live & !t50;
		}
		if any(&live) {
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_xv`.
pub(super) unsafe fn ib233167e2ea5a001(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<2> = lo(x3);
	let t5 = t3 + cat_w(t4, Z2);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<2>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i4a4c198a407b641c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = regs2(t22);
		} else {
			t20 = i6e86329bec2987ea(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = i4676da23e769e1d0(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = bsl_w(t9, t25, res);
		live = live & !t9;
	}
	if any(&live) {
		let t26 = i2b68f9dc0741a3a9(l, lid0, live, x0b, x0i, x3);
		res = bsl_w(live, t26, res);
		live = live & !live;
	}
	res
}

/// `layer_part`.
pub(super) unsafe fn ib2681b627c3889d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i155e2e3d3c310fd2(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i75e0822080ef6781(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x2, x3);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-1))));
		let t5: R<4>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = words2(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[2]);
			}
			t5 = regs4(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z2;
			t5 = iafb2cfadabd7f763(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14 = t2 & t13;
		{
			let t15 = splat(1u32);
			let t16 = x5 + t15;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = t2 & !t13;
		{
			x3 = bsl_r(t17, x5, x3);
		}
	}
	let t18 = clt_r(x2, x4);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21: R<4>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words2(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[8 + j] = vgetq_lane_u32::<0>(t26[2]);
			}
			t21 = regs4(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z2;
			t21 = iafb2cfadabd7f763(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = bsl_r(t19, t29, t20);
	}
	let mut t30 = Z2;
	let t31 = live & t20;
	let t32 = live & !t20;
	{
		t30 = bsl_r(t31, x2, t30);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = bsl_r(t32, t33, t30);
	}
	res = t30;
	return res;
}

/// `ch_is_test`.
pub(super) unsafe fn ib27a59d256730c23(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x20: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24] = [Z2; 9];
	let [mut x10, mut x11, mut x12, mut x13, mut x23] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x10 = i1402d12c24b15e5d(l, lid0, live, x0, x6);
	x11 = ic73746ec1e691f71(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x12 = i6fd4fd02b9903dc0(l, lid0, live, t0, t1, x6, t2);
	let t3 = splat(5u32);
	x13 = i6fd4fd02b9903dc0(l, lid0, live, t0, t1, x6, t3);
	let t4 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
	let t5 = eq64(x12, splat64(t4 as u64));
	let t6 = live & t5;
	if any(&t6) {
		x14 = i0fef4c6c6236848c(l, lid0, t6, x0, x4, x5, x10, x11);
		let t7 = i57119e23a1124164(l, lid0, t6, x0, x1, x2, x3, x4, x5, x6, x14, &mut x15, &mut x16);
		let t8 = !t7;
		let t9 = t6 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t6 & live;
		if any(&t11) {
			let t12 = splat64(x1 as usize as u64);
			let t13 = i0d420631e252521f(l, lid0, t11, t12, x13, x14, x15, x16, &mut x17);
			let t14 = splat(4294967295u32);
			let t15 = cne_r(t13, t14);
			res = bsl_r(t11, t15, res);
			live = live & !t11;
		}
	}
	if any(&live) {
		x18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x20 = 0u32;
		x21 = i0fef4c6c6236848c(l, lid0, live, x0, x4, x5, x10, x11);
		let mut t16 = live;
		loop {
			let t17 = splat(x20);
			let t18 = clt_r(t17, x21);
			t16 = t16 & t18;
			if !any(&t16) { break; }
			let t19 = splat64((x20 as i64) as u64);
			x22 = i6b9055e007f22be3(l, lid0, t16, x0, x4, x5, x10, x11, t19);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x22, t20);
			let t22 = t16 & t21;
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
			let t24 = t16 & live;
			if any(&t24) {
				let t25 = cat_w(lo(x22), Z2);
				x24 = idda650566f6ef327(l, lid0, t24, x0, x4, t25, &mut x23);
				let t26 = Z2;
				let t27 = ceq_r(x24, t26);
				let t28 = t24 & t27;
				{
					let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t28, t29, res);
					live = live & !t28;
				}
				let t30 = t24 & live;
				if any(&t30) {
					let t31 = splat(1u32);
					let t32 = ceq_r(x24, t31);
					let t33 = t30 & t32;
					let mut t34: R<2> = t32;
					if any(&t33) {
						let t35: R<2>;
						let t36 = bits(&t33);
						if t36.count_ones() <= 2 {
							let t37 = words2(x2);
							let t38 = words2(x3);
							let t39 = words4(x23);
							let mut t40 = [0u32; 8];
							let mut t41 = t36;
							while t41 != 0 {
								let j = t41.trailing_zeros() as usize;
								t41 &= t41 - 1;
								let t42 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t37[j], t38[j], ((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64);
								t40[j] = t42;
							}
							t35 = regs2(t40);
						} else {
							t35 = i54bcb1da4862f156(l, lid0, t33, x1, x2, x3, x23);
						}
						let t43 = ceq_r(t35, t20);
						t34 = bsl_r(t33, t43, t34);
					}
					let t44 = t30 & t34;
					{
						let t45 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x18 = bsl_r(t44, t45, x18);
					}
					let t46 = splat(6u32);
					let t47 = ceq_r(x24, t46);
					let t48 = t30 & t47;
					{
						let t49 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x19 = bsl_r(t48, t49, x19);
					}
				}
			}
			let t50 = t16 & live;
			let t51 = x20;
			x20 = x20.wrapping_add(1u32);
			t16 = t16 & live;
		}
		if any(&live) {
			let t52 = live & x18;
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t52, t53, res);
				live = live & !t52;
			}
			if any(&live) {
				let t54: R<4>;
				let t55 = bits(&live);
				if t55.count_ones() <= 2 {
					let mut t56 = [0u32; 16];
					let mut t57 = t55;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[8 + j] = (t59 >> 32) as u32;
					}
					t54 = regs4(t56);
				} else {
					let t60 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
					t54 = splat64(t60 as u64);
				}
				let t61 = eq64(x12, t54);
				let t62 = live & t61;
				{
					let t63 = !x19;
					res = bsl_r(t62, t63, res);
					live = live & !t62;
				}
				if any(&live) {
					let t64: R<4>;
					let t65 = bits(&live);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 16];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
							let t69: u64 = t68 as u64;
							t66[j] = t69 as u32;
							t66[8 + j] = (t69 >> 32) as u32;
						}
						t64 = regs4(t66);
					} else {
						let t70 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
						t64 = splat64(t70 as u64);
					}
					let t71 = eq64(x12, t64);
					let t72 = live & !t71;
					let mut t73: R<2> = t71;
					if any(&t72) {
						let t74 = !x7;
						let t75 = x19 & t74;
						let t76 = !x8;
						let t77 = t75 & t76;
						let t78 = t72 & !t77;
						let mut t79: R<2> = t77;
						if any(&t78) {
							let t80 = !x7;
							let t81 = t78 & t80;
							let mut t82: R<2> = t80;
							if any(&t81) {
								let t83 = eq64(x13, x9);
								let t84 = t81 & !t83;
								let mut t85: R<2> = t83;
								if any(&t84) {
									let t86 = i9aea369e64cc41cb(l, lid0, t84, x0, x13);
									t85 = bsl_r(t84, t86, t85);
								}
								t82 = bsl_r(t81, t85, t82);
							}
							t79 = bsl_r(t78, t82, t79);
						}
						let t87 = !t79;
						t73 = bsl_r(t72, t87, t73);
					}
					res = bsl_r(live, t73, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn ib28306d6ee9446db(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 176] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i36f569fabe94e15a(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ib28a0df4955f9cdd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ib294e341626869e0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i906d9f21d758e53b(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `merge_sort_inner`.
pub(super) unsafe fn ib2ae060d05b8f44c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z2;
	let mut x12_0 = Z4;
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 48);
		let t22 = i8d1b98d6d64b791a(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24 = t23 * t22;
		let t25 = x12_16 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x12_0 + cat_w(t26, Z2);
		sta_u32(t27, live, t0);
	}
}

/// `wv_same`.
pub(super) unsafe fn ib2c8d5dfbb87b218(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i72803df6c5acb82f(l, lid0, live, t5, t4, t6);
	let t7 = i7c63572b443c778e(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = icbe997ebadc373c4(l, lid0, t9, t17, x13);
		}
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = icbe997ebadc373c4(l, lid0, t9, t24, x8);
		}
		let t25 = ceq_r(t11, t18);
		t10 = bsl_r(t9, t25, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<2>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = icbe997ebadc373c4(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35 = clt_r(t34, t27);
		let t36 = t35 & x14;
		t26 = t26 & t36;
		if !any(&t26) { break; }
		let t37 = i6c47b3a1e2772825(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i6c47b3a1e2772825(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `probe_bound`.
pub(super) unsafe fn ib2d2bbbf9c968805(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
		let t9 = ic82fd22c545d7b01(l, lid0, t3, t8, x2);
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
						let t105 = ifc126db09d5a6d0f(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107 = ceq_r(t105, t106);
						let t108 = t91 & t107;
						let mut t109: R<2> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112 = t111 + x9;
							let t113 = t112 - t96;
							let t114: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
							let t115: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = iad4a8e556baae0a9(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120 = !t119;
							t109 = bsl_r(t108, t120, t109);
						}
						let t121 = t91 & t109;
						{
							let t122 = x1;
							x1 = x1 - t121;
						}
						let t123 = t91 & live;
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126 = x9 - t96;
							let t127 = t86 * t126;
							let t128: R<2> = lo(t127);
							let t129 = x8 + cat_w(t128, Z2);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = bsl_r(t123, t131, x9);
						}
					}
					t6 = t6 | t54;
				}
			}
			let t132: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t6[r])));
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135 = cne_r(t134, t0);
				let t136 = t132 & t135;
				let mut t137: R<2> = t135;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words2(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = regs2(t141);
					} else {
						t138 = ia78294e5de7c4f9e(l, lid0, t136, x0b, x0i, x4);
					}
					let t144 = !t138;
					t137 = bsl_r(t136, t144, t137);
				}
				let t145 = t132 & t137;
				if any(&t145) {
					t6 = t6 | t145;
				}
				let t146: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t6[r])));
				if any(&t146) {
					let t147 = i0c8756c0c13c6db5(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148 = t146 & t147;
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 200);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 200);
						let t153 = t150 - t152;
						let t154 = x1 + t153;
						x1 = bsl_r(t148, t154, x1);
						t6 = t6 | t148;
					}
					let t155: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t146[r], live[r]), t6[r])));
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
						let t158 = ceq_r(t157, t0);
						let t159 = t155 & t158;
						if any(&t159) {
							let t160 = x1 + x5;
							x1 = bsl_r(t159, t160, x1);
							t6 = t6 | t159;
						}
						let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t6[r])));
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 200);
								let t165 = clt_r(x10, t164);
								let t166 = t162 & t165;
								let mut t167: R<2> = t165;
								if any(&t166) {
									let t168 = ix_on(t166, t10);
									let t169 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t168, 80);
									let t170 = clt_r(x10, t169);
									t167 = bsl_r(t166, t170, t167);
								}
								let t171 = t162 & t167;
								let mut t172: R<2> = t167;
								if any(&t171) {
									let t173 = ix_on(t171, t10);
									let t174 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t173, 80);
									let t175: R<2> = lo(x10);
									let t176 = t174 + cat_w(t175, Z2);
									let t177 = lda_u8(t176, t171);
									let t178: R<2>;
									let t179 = bits(&t171);
									if t179.count_ones() <= 2 {
										let t180 = words2(x10);
										let mut t181 = [0u32; 8];
										let mut t182 = t179;
										while t182 != 0 {
											let j = t182.trailing_zeros() as usize;
											t182 &= t182 - 1;
											let t183 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t180[j]);
											t181[j] = t183;
										}
										t178 = regs2(t181);
									} else {
										let t184: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t185: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t186 = cat_w(lo(t184), lo(t185));
										let t187 = splat64(x0b as usize as u64) + t186;
										let t188 = cat_w(lo(t187), hi(t187));
										t178 = icf0024cbfeca44f8(l, lid0, t171, t188, x10);
									}
									let t189 = ceq_r(t177, t178);
									t172 = bsl_r(t171, t189, t172);
								}
								t162 = t162 & t172;
								if !any(&t162) { break; }
								let t190 = x10;
								x10 = x10 - t162;
							}
							let t191 = ix_on(t161, t1);
							let t192 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t191, 200);
							let t193 = ceq_r(x10, t192);
							let t194 = t161 & t193;
							if any(&t194) {
								let t195 = ix_on(t194, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t195, 80);
								let t196 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t196, 80);
								let mut t197 = t194;
								loop {
									let t198 = clt_r(x11, x12);
									t197 = t197 & t198;
									if !any(&t197) { break; }
									let t199 = x11 + x12;
									x13 = R(core::array::from_fn(|r| vshlq_u32(t199[r], vdupq_n_s32(-1))));
									let t200: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t201: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t202 = cat_w(lo(t200), lo(t201));
									let t203 = splat64(x0b as usize as u64) + t202;
									let t204 = cat_w(lo(t203), hi(t203));
									let t205 = ifc126db09d5a6d0f(l, lid0, t197, t204, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t206 = splat(0i32 as u32);
									let t207: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t205[r]), vreinterpretq_s32_u32(t206[r]))));
									let t208 = t197 & t207;
									{
										let t209 = splat(1u32);
										let t210 = x13 + t209;
										x11 = bsl_r(t208, t210, x11);
									}
									let t211 = t197 & !t207;
									{
										x12 = bsl_r(t211, x13, x12);
									}
								}
								x14 = x11;
								let t212 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t212, 80);
								let mut t213 = t194;
								loop {
									let t214 = clt_r(x11, x12);
									t213 = t213 & t214;
									if !any(&t213) { break; }
									let t215 = x11 + x12;
									x15 = R(core::array::from_fn(|r| vshlq_u32(t215[r], vdupq_n_s32(-1))));
									let t216: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t217: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t218 = cat_w(lo(t216), lo(t217));
									let t219 = splat64(x0b as usize as u64) + t218;
									let t220 = cat_w(lo(t219), hi(t219));
									let t221 = ifc126db09d5a6d0f(l, lid0, t213, t220, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t222 = splat(0i32 as u32);
									let t223: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t221[r]), vreinterpretq_s32_u32(t222[r]))));
									let t224 = t213 & t223;
									{
										let t225 = splat(1u32);
										let t226 = x15 + t225;
										x11 = bsl_r(t224, t226, x11);
									}
									let t227 = t213 & !t223;
									{
										x12 = bsl_r(t227, x15, x12);
									}
								}
								let t228 = x11 - x14;
								let t229 = x1 + t228;
								x1 = bsl_r(t194, t229, x1);
								t6 = t6 | t194;
							}
							let t230: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t6[r])));
							if any(&t230) {
								x16 = t4;
								x17 = 0u32;
								let t231: R<2>;
								let t232 = bits(&t230);
								if t232.count_ones() <= 2 {
									let mut t233 = [0u32; 8];
									let mut t234 = t232;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t236 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t235);
										t233[j] = t236;
									}
									t231 = regs2(t233);
								} else {
									t231 = if0d8b5b59f0be40f(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t231;
								let mut t237 = t230;
								loop {
									let t238 = splat(x17);
									let t239 = clt_r(t238, x18);
									let t240 = ceq_r(x16, t4);
									let t241 = t239 & t240;
									t237 = t237 & t241;
									if !any(&t237) { break; }
									let mut t242 = Z2;
									let t243: R<4>;
									let t244 = bits(&t237);
									if t244.count_ones() <= 2 {
										let mut t245 = [0u32; 16];
										let mut t246 = t244;
										while t246 != 0 {
											let j = t246.trailing_zeros() as usize;
											t246 &= t246 - 1;
											let t247: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t248 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t247, x17);
											let t249: u64 = t248 as usize as u64;
											t245[j] = t249 as u32;
											t245[8 + j] = (t249 >> 32) as u32;
										}
										t243 = regs4(t245);
									} else {
										t243 = ia40b53429d39a233(l, lid0, t237, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t243;
									let t250 = addrs_w(x19, t237);
									let t251 = x19 + splat64(4u64);
									let t252: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(4u64 as u64 as usize));
									let t253 = ldj_u32(|j| (t252[j] as *const u8) as *const u8);
									let t254 = splat(2u32);
									let t255 = ceq_r(t253, t254);
									let t256 = t237 & t255;
									let mut t257: R<2> = t255;
									if any(&t256) {
										let t258 = x19 + splat64(0u64);
										let t259: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(0u64 as u64 as usize));
										let t260 = ldj_u32(|j| (t259[j] as *const u8) as *const u8);
										let t261 = ix_on(t256, t1);
										let t262 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t261, 200);
										let t263 = cge_r(t260, t262);
										t257 = bsl_r(t256, t263, t257);
									}
									x20 = t257;
									x21 = 0u32;
									let mut t264 = t237;
									loop {
										let t265 = ix_on(t264, t1);
										let t266 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t265, 200);
										let t267 = splat(x21);
										let t268 = clt_r(t267, t266);
										let t269 = t268 & x20;
										t264 = t264 & t269;
										if !any(&t264) { break; }
										let t270: R<2>;
										let t271 = bits(&t264);
										if t271.count_ones() <= 2 {
											let t272 = words4(x19);
											let mut t273 = [0u32; 8];
											let mut t274 = t271;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t272[8 + j] as u64) << 32 | t272[j] as u64) as usize as *const u8, x21);
												t273[j] = t275;
											}
											t270 = regs2(t273);
										} else {
											let t276 = splat(x21);
											t270 = ifb0d6a70d95b3f3a(l, lid0, t264, x19, t276);
										}
										let t277: R<2>;
										let t278 = bits(&t264);
										if t278.count_ones() <= 2 {
											let mut t279 = [0u32; 8];
											let mut t280 = t278;
											while t280 != 0 {
												let j = t280.trailing_zeros() as usize;
												t280 &= t280 - 1;
												let t281 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t279[j] = t281;
											}
											t277 = regs2(t279);
										} else {
											let t282: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t283: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t284 = cat_w(lo(t282), lo(t283));
											let t285 = splat64(x0b as usize as u64) + t284;
											let t286 = cat_w(lo(t285), hi(t285));
											let t287 = splat(x21);
											t277 = icf0024cbfeca44f8(l, lid0, t264, t286, t287);
										}
										let t288 = ceq_r(t270, t277);
										x20 = bsl_r(t264, t288, x20);
										let t289 = t264 & live;
										let t290 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t291 = !x20;
									let t292 = t237 & t291;
									if any(&t292) {
										t242 = t242 | t292;
									}
									let t293: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t237[r], live[r]), t242[r])));
									if any(&t293) {
										let t294: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t295: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t296 = cat_w(lo(t294), lo(t295));
										let t297 = splat64(x0b as usize as u64) + t296;
										let t298 = cat_w(lo(t297), hi(t297));
										ie09c36ff4b818843(l, lid0, t293, t298, x19);
										let t299 = ix_on(t293, t1);
										let t300 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t299, 200);
										let t301 = ix_on(t293, t1);
										let t302 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t301, 200);
										let t303 = t300 - t302;
										x16 = bsl_r(t293, t303, x16);
									}
									let t304 = t237 & live;
									let t305 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t306 = ceq_r(x16, t4);
								let t307 = t230 & t306;
								let mut t308: R<2> = t306;
								if any(&t307) {
									let t309 = ix_on(t307, t1);
									let t310 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t309, 200);
									let t311 = splat(1u32);
									let t312 = ceq_r(t310, t311);
									t308 = bsl_r(t307, t312, t308);
								}
								let t313 = t230 & t308;
								let mut t314: R<2> = t308;
								if any(&t313) {
									let t315 = ix_on(t313, t10);
									let t316 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t315, 80);
									let t317 = ne64(t316, splat64(0u64));
									t314 = bsl_r(t313, t317, t314);
								}
								let t318 = t230 & t314;
								let mut t319: R<2> = t314;
								if any(&t318) {
									let t320 = ix_on(t318, t10);
									let t321 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t320, 80);
									let t322 = splat(2u32);
									let t323 = cne_r(t321, t322);
									t319 = bsl_r(t318, t323, t319);
								}
								let t324 = t230 & t319;
								if any(&t324) {
									let t325 = ix_on(t324, t10);
									let t326 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t325, 80);
									let t327: R<2>;
									let t328 = bits(&t324);
									if t328.count_ones() <= 2 {
										let mut t329 = [0u32; 8];
										let mut t330 = t328;
										while t330 != 0 {
											let j = t330.trailing_zeros() as usize;
											t330 &= t330 - 1;
											let t331 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t329[j] = t331;
										}
										t327 = regs2(t329);
									} else {
										let t332: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t333: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t334 = cat_w(lo(t332), lo(t333));
										let t335 = splat64(x0b as usize as u64) + t334;
										let t336 = cat_w(lo(t335), hi(t335));
										t327 = icf0024cbfeca44f8(l, lid0, t324, t336, t0);
									}
									let t337: R<4>;
									let t338 = bits(&t324);
									if t338.count_ones() <= 2 {
										let t339 = words4(t326);
										let t340 = words2(t327);
										let mut t341 = [0u32; 16];
										let mut t342 = t338;
										while t342 != 0 {
											let j = t342.trailing_zeros() as usize;
											t342 &= t342 - 1;
											let t343 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j]);
											let t344: u64 = t343 as usize as u64;
											t341[j] = t344 as u32;
											t341[8 + j] = (t344 >> 32) as u32;
										}
										t337 = regs4(t341);
									} else {
										t337 = i36d67f34075042e9(l, lid0, t324, t326, t327);
									}
									x22 = t337;
									let t345 = addrs_w(x22, t324);
									let t346 = ne64(x22, splat64(0u64));
									let t347 = t324 & t346;
									if any(&t347) {
										let t348: R<4>;
										let t349 = bits(&t347);
										if t349.count_ones() <= 2 {
											let mut t350 = [0u32; 16];
											let mut t351 = t349;
											while t351 != 0 {
												let j = t351.trailing_zeros() as usize;
												t351 &= t351 - 1;
												let t352 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t353: u64 = t352 as u64;
												t350[j] = t353 as u32;
												t350[8 + j] = (t353 >> 32) as u32;
											}
											t348 = regs4(t350);
										} else {
											let t354: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t355: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t356 = cat_w(lo(t354), lo(t355));
											let t357 = splat64(x0b as usize as u64) + t356;
											let t358 = cat_w(lo(t357), hi(t357));
											t348 = i67f0783701390ef3(l, lid0, t347, t358, 0u32);
										}
										let t359 = i581794477f5ef7a3(l, lid0, t347, x22, t348);
										let t360 = ix_on(t347, t10);
										let t361 = ld_u32((t359.as_ptr() as *const u8) as *const u8, t360, 8);
										x23_0 = bsl_r(t347, t361, x23_0);
										let t362 = ix_on(t347, t10);
										let t363 = ld_u32((t359.as_ptr() as *const u8).wrapping_add(4) as *const u8, t362, 8);
										x23_4 = bsl_r(t347, t363, x23_4);
										let t364 = x23_4 - x23_0;
										x16 = bsl_r(t347, t364, x16);
									}
								}
								x24 = 0u32;
								let t365: R<2>;
								let t366 = bits(&t230);
								if t366.count_ones() <= 2 {
									let mut t367 = [0u32; 8];
									let mut t368 = t366;
									while t368 != 0 {
										let j = t368.trailing_zeros() as usize;
										t368 &= t368 - 1;
										let t369: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t370 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t369);
										t367[j] = t370;
									}
									t365 = regs2(t367);
								} else {
									t365 = if0d8b5b59f0be40f(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t365;
								let mut t371 = t230;
								loop {
									let t372 = splat(x24);
									let t373 = clt_r(t372, x25);
									let t374 = ceq_r(x16, t4);
									let t375 = t373 & t374;
									t371 = t371 & t375;
									if !any(&t371) { break; }
									let mut t376 = Z2;
									let t377: R<4>;
									let t378 = bits(&t371);
									if t378.count_ones() <= 2 {
										let mut t379 = [0u32; 16];
										let mut t380 = t378;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t382 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t381, x24);
											let t383: u64 = t382 as usize as u64;
											t379[j] = t383 as u32;
											t379[8 + j] = (t383 >> 32) as u32;
										}
										t377 = regs4(t379);
									} else {
										t377 = ia40b53429d39a233(l, lid0, t371, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t377;
									let t384 = addrs_w(x26, t371);
									let t385 = x26 + splat64(4u64);
									let t386: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(4u64 as u64 as usize));
									let t387 = ldj_u32(|j| (t386[j] as *const u8) as *const u8);
									let t388 = ceq_r(t387, t0);
									let t389 = t371 & t388;
									let mut t390: R<2> = t388;
									if any(&t389) {
										let t391 = x26 + splat64(0u64);
										let t392: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(0u64 as u64 as usize));
										let t393 = ldj_u32(|j| (t392[j] as *const u8) as *const u8);
										let t394 = ix_on(t389, t1);
										let t395 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t394, 200);
										let t396 = ceq_r(t393, t395);
										t390 = bsl_r(t389, t396, t390);
									}
									x27 = t390;
									x28 = 0u32;
									let mut t397 = t371;
									loop {
										let t398 = ix_on(t397, t1);
										let t399 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t398, 200);
										let t400 = splat(x28);
										let t401 = clt_r(t400, t399);
										let t402 = t401 & x27;
										t397 = t397 & t402;
										if !any(&t397) { break; }
										let t403: R<2>;
										let t404 = bits(&t397);
										if t404.count_ones() <= 2 {
											let t405 = words4(x26);
											let mut t406 = [0u32; 8];
											let mut t407 = t404;
											while t407 != 0 {
												let j = t407.trailing_zeros() as usize;
												t407 &= t407 - 1;
												let t408 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t405[8 + j] as u64) << 32 | t405[j] as u64) as usize as *const u8, x28);
												t406[j] = t408;
											}
											t403 = regs2(t406);
										} else {
											let t409 = splat(x28);
											t403 = ifb0d6a70d95b3f3a(l, lid0, t397, x26, t409);
										}
										let t410: R<2>;
										let t411 = bits(&t397);
										if t411.count_ones() <= 2 {
											let mut t412 = [0u32; 8];
											let mut t413 = t411;
											while t413 != 0 {
												let j = t413.trailing_zeros() as usize;
												t413 &= t413 - 1;
												let t414 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t412[j] = t414;
											}
											t410 = regs2(t412);
										} else {
											let t415: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t416: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t417 = cat_w(lo(t415), lo(t416));
											let t418 = splat64(x0b as usize as u64) + t417;
											let t419 = cat_w(lo(t418), hi(t418));
											let t420 = splat(x28);
											t410 = icf0024cbfeca44f8(l, lid0, t397, t419, t420);
										}
										let t421 = ceq_r(t403, t410);
										x27 = bsl_r(t397, t421, x27);
										let t422 = t397 & live;
										let t423 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t424 = !x27;
									let t425 = t371 & t424;
									if any(&t425) {
										t376 = t376 | t425;
									}
									let t426: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t371[r], live[r]), t376[r])));
									if any(&t426) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t427 = t426;
										loop {
											let t428 = ix_on(t427, t1);
											let t429 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t428, 200);
											let t430 = splat(x30);
											let t431 = clt_r(t430, t429);
											t427 = t427 & t431;
											if !any(&t427) { break; }
											let t432 = ix_on(t427, t10);
											let t433 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t432, 80);
											let t434: R<4>;
											let t435 = bits(&t427);
											if t435.count_ones() <= 2 {
												let mut t436 = [0u32; 16];
												let mut t437 = t435;
												while t437 != 0 {
													let j = t437.trailing_zeros() as usize;
													t437 &= t437 - 1;
													let t438 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t439: u64 = t438 as u64;
													t436[j] = t439 as u32;
													t436[8 + j] = (t439 >> 32) as u32;
												}
												t434 = regs4(t436);
											} else {
												let t440: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
												let t441: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
												let t442 = cat_w(lo(t440), lo(t441));
												let t443 = splat64(x0b as usize as u64) + t442;
												let t444 = cat_w(lo(t443), hi(t443));
												t434 = i67f0783701390ef3(l, lid0, t427, t444, x30);
											}
											let t445: R<4>;
											let t446 = bits(&t427);
											if t446.count_ones() <= 2 {
												let t447 = words4(t433);
												let t448 = words4(x29);
												let t449 = words4(t434);
												let mut t450 = [0u32; 16];
												let mut t451 = t446;
												while t451 != 0 {
													let j = t451.trailing_zeros() as usize;
													t451 &= t451 - 1;
													let t452 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t447[8 + j] as u64) << 32 | t447[j] as u64) as usize as *const u8, 0u32, (t448[8 + j] as u64) << 32 | t448[j] as u64, (t449[8 + j] as u64) << 32 | t449[j] as u64);
													let t453: u64 = t452;
													t450[j] = t453 as u32;
													t450[8 + j] = (t453 >> 32) as u32;
												}
												t445 = regs4(t450);
											} else {
												t445 = icc0936314fd6ce59(l, lid0, t427, t433, 0u32, x29, t434);
											}
											x29 = bsl_w(t427, t445, x29);
											let t454 = t427 & live;
											let t455 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t456 = ix_on(t426, t10);
										let t457 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t456, 80);
										let t458: R<4>;
										let t459 = bits(&t426);
										if t459.count_ones() <= 2 {
											let t460 = words4(t457);
											let t461 = words4(x29);
											let mut t462 = [0u32; 16];
											let mut t463 = t459;
											while t463 != 0 {
												let j = t463.trailing_zeros() as usize;
												t463 &= t463 - 1;
												let t464 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t460[8 + j] as u64) << 32 | t460[j] as u64) as usize as *const u8, 0u32, x24, (t461[8 + j] as u64) << 32 | t461[j] as u64);
												let t465: u64 = t464;
												t462[j] = t465 as u32;
												t462[8 + j] = (t465 >> 32) as u32;
											}
											t458 = regs4(t462);
										} else {
											t458 = i121ee0d20bc50bf1(l, lid0, t426, t457, 0u32, x24, x29);
										}
										let t466: R<2> = lo(t458);
										x16 = bsl_r(t426, t466, x16);
									}
									let t467 = t371 & live;
									let t468 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t469 = ceq_r(x16, t4);
								let mut t470 = Z2;
								let t471 = t230 & t469;
								let t472 = t230 & !t469;
								{
									t470 = bsl_r(t471, x5, t470);
								}
								{
									t470 = bsl_r(t472, x16, t470);
								}
								let t473 = x1 + t470;
								x1 = bsl_r(t230, t473, x1);
							}
						}
					}
				}
			}
		}
		let t474 = t3 & live;
	}
	res = x1;
	return res;
}

/// `sk_atomic_register`.
pub(super) unsafe fn ib2ebf4934e4a0fa4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1 = x1 & t0;
	let t2: R<2> = lo(t1);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z2);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6 = x1 & t5;
	let t7 = splat(8u32);
	x4 = t7 * t6;
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31)))))));
		let t11 = splat(255u32);
		let t12 = t10 & t11;
		let t13 = cge_r(t12, x2);
		let t14 = t8 & t13;
		{
			live = live & !t14;
		}
		let t15 = t8 & live;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t17 = !t16;
			let t18 = x5 & t17;
			let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t20 = t18 | t19;
			x6 = ife9d57c6dc79fc4e(l, lid0, t15, x3, x5, t20);
			let t21 = ceq_r(x6, x5);
			let t22 = t15 & t21;
			{
				live = live & !t22;
			}
			let t23 = t15 & live;
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24 = t8 & live;
		t8 = t8 & live;
	}
}

/// `ic_get`.
pub(super) unsafe fn ib2eedb7de6deb8a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8 = ceq_r(x2, t7);
	let t9 = t8 & live;
	if any(&t9) {
		let t10 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t11: R<2> = lo(x1);
		let t12: R<2> = lo(x3);
		let t13 = cat_w(t11, Z2) * cat_w(t12, Z2);
		let t14 = i8f3062660cf2841b(l, lid0, live, x3);
		let t15 = if686c342a652ee2a(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17 = ceq_r(x2, t16);
	let t18 = t17 & live;
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21 = x7 - x6;
			let t22 = cgt_r(t21, t7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(-1))));
			let t24: R<2>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = words4(x0);
				let t27 = words2(x8);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = id3dcf45f96c227e1(l, lid0, t20, x0, x8);
			}
			let t31 = cle_r(t24, x1);
			let t32 = t20 & t31;
			{
				x6 = bsl_r(t32, x8, x6);
			}
			let t33 = t20 & !t31;
			{
				x7 = bsl_r(t33, x8, x7);
			}
		}
		let t34 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t35: R<2> = lo(x6);
		let t36: R<2> = lo(x3);
		let t37 = cat_w(t35, Z2) * cat_w(t36, Z2);
		let t38 = i8f3062660cf2841b(l, lid0, live, x3);
		let t39 = if686c342a652ee2a(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41 = ceq_r(x2, t40);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ceq_r(x3, t4);
		let mut t44 = Z4;
		let t45 = live & t43;
		let t46 = live & !t43;
		{
			let t47 = splat64(0u64);
			t44 = bsl_w(t45, t47, t44);
		}
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words4(x0);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i6a77f5b9a2577c76(l, lid0, t46, x0);
			}
			let t55: R<2> = lo(x1);
			let t56: R<2> = lo(x3);
			let t57 = cat_w(t55, Z2) * cat_w(t56, Z2);
			let t58: R<4>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = words2(x3);
				let mut t61 = [0u32; 16];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[8 + j] = (t64 >> 32) as u32;
				}
				t58 = regs4(t61);
			} else {
				t58 = i8f3062660cf2841b(l, lid0, t46, x3);
			}
			let t65: R<4>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = words4(t48);
				let t68 = words4(t57);
				let t69 = words4(t58);
				let mut t70 = [0u32; 16];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[8 + j] as u64) << 32 | t68[j] as u64, (t69[8 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t65 = regs4(t70);
			} else {
				t65 = if686c342a652ee2a(l, lid0, t46, t48, t57, t58);
			}
			t44 = bsl_w(t46, t65, t44);
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = i3a0e1f38775a9b72(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82 = ceq_r(x2, t81);
	let t83 = t82 & live;
	if any(&t83) {
		x10 = i33587c85458ef7c7(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z2);
		let t88 = i7a07396f215cbf07(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<2> = lo(x11);
		let t90: R<2> = lo(x3);
		let t91 = cat_w(t89, Z2) * cat_w(t90, Z2);
		let t92 = i8f3062660cf2841b(l, lid0, live, x3);
		x13 = if686c342a652ee2a(l, lid0, live, x10, t91, t92);
		let t93: R<2> = lo(x11);
		let t94: R<2> = lo(x4);
		let t95 = cat_w(t93, Z2) * cat_w(t94, Z2);
		let t96 = x12 + t95;
		let t97 = i8f3062660cf2841b(l, lid0, live, x4);
		x14 = if686c342a652ee2a(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = lo(x14) & t98;
		let t99 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101 = x1 & t98;
		let t102: R<2> = lo(t101);
		let t103: R<2> = lo(x15);
		let t104 = cat_w(t102, Z2) * cat_w(t103, Z2);
		let t105 = t100 + t104;
		let t106 = i8f3062660cf2841b(l, lid0, live, x15);
		x16 = if686c342a652ee2a(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = i6a77f5b9a2577c76(l, lid0, live, x0);
	let t109: R<2> = lo(x1);
	let t110: R<2> = lo(x4);
	let t111 = cat_w(t109, Z2) * cat_w(t110, Z2);
	let t112 = i8f3062660cf2841b(l, lid0, live, x4);
	x17 = if686c342a652ee2a(l, lid0, live, t108, t111, t112);
	let t113 = i33587c85458ef7c7(l, lid0, live, x0);
	let t114: R<2> = lo(x3);
	let t115 = x17 * cat_w(t114, Z2);
	let t116 = i8f3062660cf2841b(l, lid0, live, x3);
	let t117 = if686c342a652ee2a(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `k0_is_shape`.
pub(super) unsafe fn ib2f6d02c137666d5(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if (x0.wrapping_add(224usize) as *const i64).read_unaligned() == 0i64 { u32::MAX } else { 0 });
	if !((((x0.wrapping_add(224usize) as *const i64).read_unaligned()) == (0i64))) {
		let t1 = ie30197174507ac87(l, lid0, splat(u32::MAX), x0, x1);
		let t2 = splat(18u32);
		t0 = cne_r(t1, t2);
	}
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t0, t3, res);
		live = live & !t0;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), x0, x1, 2u32);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i0b010f8b7f2bb112(l, lid0, live, x0, x1, 2u32);
		}
		x2 = t4;
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x2, t9);
		let t11 = live & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<4>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x2);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i64bc8b8e42ae5ebb(l, lid0, x0, t15[j]);
					let t19: u64 = t18 as u64;
					t16[j] = t19 as u32;
					t16[8 + j] = (t19 >> 32) as u32;
				}
				t13 = regs4(t16);
			} else {
				let t20 = splat64(x0 as usize as u64);
				t13 = i1191676f798a88c6(l, lid0, t11, t20, x2);
			}
			let t21 = eq64(t13, splat64((x0.wrapping_add(224usize) as *const i64).read_unaligned() as u64));
			t12 = bsl_r(t11, t21, t12);
		}
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_name`.
pub(super) unsafe fn ib316ba7b47acd3cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 24] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: u32 = 0;
	let mut x6_12: u32 = 0;
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	x6_8 = 0u32;
	x6_12 = 0u32;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t0: u32;
	if ((x1) > (0u32)) {
		t0 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	x6_8 = x5.wrapping_add(t0);
	x6_12 = x5.wrapping_add((x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned());
	x6_16 = 0i32 != 0;
	let mut t1 = [0u8; 24];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x6_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x6_12);
	(t1.as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16);
	(t1.as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17);
	(t1.as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20);
	res = (t1.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `runs_same`.
pub(super) unsafe fn ib31cdc434f95ab52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = i61236e0dd72aa90f(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x1);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], x3);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			let t11 = splat(x3);
			t3 = i1c5ec8f209decd30(l, lid0, t0, x0, x1, t11);
		}
		let t12: R<4>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x0);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], x3);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t12 = regs4(t16);
		} else {
			let t20 = splat(x3);
			t12 = i1c5ec8f209decd30(l, lid0, t0, x0, x2, t20);
		}
		let t21 = ne64(t3, t12);
		let t22 = t0 & t21;
		{
			let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t22, t23, res);
			live = live & !t22;
		}
		let t24 = t0 & live;
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `unheld_one`.
pub(super) unsafe fn ib33645c6509f4111(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i0f379aecdfbc43ea(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = i78e6e122052598cd(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z2;
		x9 = t10;
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = regs2(t13);
		} else {
			let t16 = ib982d6185cf64269(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z2;
		loop {
			let t19 = clt_r(x9, x10);
			t17 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t17[r], t18[r]), t19[r])));
			if !any(&t17) { break; }
			let t20 = x9 + x10;
			x11 = R(core::array::from_fn(|r| vshlq_u32(t20[r], vdupq_n_s32(-1))));
			let t21: R<4>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words2(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = regs4(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = i1c5ec8f209decd30(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30 = t17 & t29;
			if any(&t30) {
				let t31: R<2>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = words2(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = regs2(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i3a9a1e2bf6fa96be(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t38[r]))));
				let t40 = t30 & t39;
				{
					res = bsl_r(t40, t10, res);
					live = live & !t40;
				}
				let t41: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t30[r], live[r]), t18[r])));
				if any(&t41) {
					t18 = t18 | t41;
				}
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t18[r])));
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44 = t42 & t43;
				{
					let t45 = splat(1u32);
					let t46 = x11 + t45;
					x9 = bsl_r(t44, t46, x9);
				}
				let t47 = t42 & !t43;
				{
					x10 = bsl_r(t47, x11, x10);
				}
			}
			t17 = t17 & live;
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = i78e6e122052598cd(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = words2(x7);
						let t54 = words4(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						let t57 = splat(x13);
						i7c9459bd73b0d288(l, lid0, live, t56, x7, t57, t51);
					}
					let t58 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t59 = splat64(x6 as usize as u64);
				let t60 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t59, x7, t60);
			}
			let t61 = splat(1u32);
			res = bsl_r(live, t61, res);
			live = live & !live;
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

/// `wv_map_holds`.
pub(super) unsafe fn ib3a6d056ae51b3b6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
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
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i4676da23e769e1d0(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = x11 as usize;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = ifdd55757cc152651(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = x13 as usize;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

