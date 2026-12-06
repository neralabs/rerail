//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_hash_inner`.
pub(super) unsafe fn i4fd944972e1602cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z2; 2];
	let mut x17 = Z4;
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
		let t11 = i7f4ccdb4c2987d5b(l, lid0, live, arg0, arg1, arg2);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifcad5b58eb78c146(l, lid0, live, t12);
		let t14 = i32298452a094d025(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z2;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19 = tst_r(t18, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<4>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[2]);
				}
				t21 = regs4(t23);
			} else {
				t21 = if13bdf5cd46a871b(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<2>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = words4(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				t27 = i3c61aab5cc6e7272(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = bsl_r(t20, t27, x14);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(x14, t34);
			let t36 = t20 & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39 = tst_r(t38, t38);
				let mut t40 = Z2;
				let t41 = t36 & t39;
				let t42 = t36 & !t39;
				{
					t40 = bsl_r(t41, t34, t40);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = bsl_r(t42, t43, t40);
				}
				x14 = bsl_r(t36, t40, x14);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46 = tst_r(t45, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48: R<4>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t50);
			} else {
				t48 = if13bdf5cd46a871b(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<2>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = words4(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t57);
			} else {
				t54 = i3c61aab5cc6e7272(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = bsl_r(t47, t54, x15);
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x15, t61);
			let t63 = t47 & t62;
			{
				x15 = bsl_r(t63, t61, x15);
			}
		}
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = icfb064eb423a1332(l, lid0, live, t64, t0);
		let t65 = cat_w(live, live);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69 = cat_w(live, live);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `keys_of`.
pub(super) unsafe fn i506ec0c0a150216d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i0b6ba7e4077188ea(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i0b6ba7e4077188ea(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i5070ce2bae4a41ba(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14 = ic1fca8baeddcb2ef(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = tst_r(t20, t20);
		let mut t21 = Z2;
		let t22 = live & x3;
		let t23 = live & !x3;
		{
			let t24 = splat((-1i32) as u32);
			t21 = bsl_r(t22, t24, t21);
		}
		if any(&t23) {
			let mut t25 = Z2;
			let t26 = t23 & x4_64;
			let t27 = t23 & !x4_64;
			if any(&t26) {
				let t28 = x2 - x4_44;
				let t29: R<2>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = words4(x4_0);
					let t32 = words2(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = regs2(t33);
				} else {
					t29 = i3a9a1e2bf6fa96be(l, lid0, t26, x4_0, t28);
				}
				t25 = bsl_r(t26, t29, t25);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = bsl_r(t27, t36, t25);
			}
			t21 = bsl_r(t23, t25, t21);
		}
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `wn_vbytes`.
#[inline]
pub(super) unsafe fn i50901d385d309e0c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(8u32);
	let t3 = t2 * t1;
	let t4 = t2 + t3;
	res = t4 + t2;
	return res;
}

/// `po_holds`.
pub(super) unsafe fn i509556976c32f4bc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let t0 = splat(x2);
	x5 = i56d35e1a02ec3337(l, lid0, live, x0, x1b, x1i, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x5);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = splat(x2);
		let t5 = ia4151bab9418d695(l, lid0, t1, x0, x1b, x1i, t4, x4, &mut x6);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = eq64(x6, x3);
		let t9 = t7 & t8;
		let t10 = t1 & t9;
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn i509e9d25d753dd0f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6e833c30df1d3e1e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6e833c30df1d3e1e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `src_item`.
pub(super) unsafe fn i5122907a8aee7c3b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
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
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 120);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 120);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `ch_view_arity`.
pub(super) unsafe fn i513bcf6c9d7ca284(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `merge_segments_inner`.
pub(super) unsafe fn i51a9f8e161335280(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i205e1cb4f68ef3ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i51c0f7b2339507ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t23 = i2336352a7e65214f(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	if93e2e75e4a8051e(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ch_pv_head_rel`.
pub(super) unsafe fn i51c9a20baecd7001(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 56);
		res = bsl_w(t5, t7, res);
		live = live & !t5;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 56);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, t12[j], 8u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			t10 = i1d6107b802806e0e(l, lid0, live, t16, t9, 8u32);
		}
		x2 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 56);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(t18);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, t21[j], 4u32);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i1d6107b802806e0e(l, lid0, live, t25, t18, 4u32);
		}
		x3 = t19;
		let t26 = ix_on(live, t0);
		let t27 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t26, 56);
		let t28 = splat(1u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31 = ix_on(t30, t0);
			let t32 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t31, 56);
			let t33: R<2>;
			let t34 = bits(&t30);
			if t34.count_ones() <= 2 {
				let t35 = words2(t32);
				let t36 = words2(x2);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i71750972badcb608(l, lid0, splat(u32::MAX), t35[j], t36[j], 2u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(2u32);
				t33 = i2e54f17b03247c05(l, lid0, t30, t32, x2, t40);
			}
			let t41 = cat_w(lo(t33), Z2);
			res = bsl_w(t30, t41, res);
			live = live & !t30;
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 56);
			let t44 = splat(3u32);
			let t45 = ceq_r(x3, t44);
			let t46 = splat(4u32);
			let t47 = ceq_r(x3, t46);
			let t48 = t45 | t47;
			let mut t49 = Z2;
			let t50 = live & t48;
			let t51 = live & !t48;
			{
				t49 = bsl_r(t50, t28, t49);
			}
			{
				t49 = bsl_r(t51, t3, t49);
			}
			let t52: R<2>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = words2(t43);
				let t55 = words2(x2);
				let t56 = words2(t49);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i71750972badcb608(l, lid0, splat(u32::MAX), t54[j], t55[j], t56[j]);
					t57[j] = t59;
				}
				t52 = regs2(t57);
			} else {
				t52 = i2e54f17b03247c05(l, lid0, live, t43, x2, t49);
			}
			let t60 = cat_w(lo(t52), Z2);
			res = bsl_w(live, t60, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_ctz32`.
pub(super) unsafe fn i51df17bd0d2b48f5(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(32u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = t0 - x0;
		let t7 = x0 & t6;
		let t8: R<2> = R(core::array::from_fn(|r| vclzq_u32(t7[r])));
		let t9 = splat(31u32);
		let t10 = t9 - t8;
		t2 = bsl_r(t4, t10, t2);
	}
	res = t2;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn i51e5734f67d58c14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 144] {
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	let t0 = ic5019143fe5fb33d(l, lid0, live, arg0, x1, x2, x3, x4, x5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	res = (t0.as_ptr() as *const [u8; 144]).read_unaligned();
	return res;
}

/// `text_ok`.
pub(super) unsafe fn i51fcfb813d3d8df5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i06ea902436709e22(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `ch_analyse`.
#[inline(never)]
pub(super) unsafe fn i5201cf972f789ed3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x41 = [[0u8; 208]; 8];
	let mut x47 = [[0u8; 208]; 8];
	let mut x54 = [[0u8; 208]; 8];
	let mut x59 = [[0u8; 208]; 8];
	let mut x64 = [[0u8; 208]; 8];
	let mut x66 = [[0u8; 208]; 8];
	let mut x68 = [[0u8; 208]; 8];
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x50: u32 = 0;
	let mut x56: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69, mut x70] = [Z2; 31];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z4; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	let t0 = splat(32u32);
	let t1 = cgt_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = Z2;
		x7 = t4;
		x8 = t4;
		let t5 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
		let t6 = words2(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = i57f635dfcafdb72d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9 = cne_r(x10, t8);
			t7 = t7 & t9;
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = x8 - t7;
			let t11 = t7 & live;
			x10 = i57f635dfcafdb72d(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13 = cgt_r(x8, t12);
		let t14 = live & t13;
		{
			let t15 = splat(1u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19 = cne_r(x11, t18);
				t17 = t17 & t19;
				if !any(&t17) { break; }
				let mut t20 = Z2;
				x12 = i13051206617fb895(l, lid0, t17, x0, x11);
				x13 = i01879d3765351561(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23 = t21 | t22;
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25 = t23 | t24;
				let t26 = t17 & t25;
				{
					let t27 = splat(1u32);
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t20[r])));
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i0384e824da11eec9(l, lid0, t28, x0, t29, x11);
					let t31 = !t30;
					let t32 = t28 & t31;
					if any(&t32) {
						t20 = t20 | t32;
					}
					let t33: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t20[r])));
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35 = ceq_r(x14, t18);
							let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[r])));
							t34 = t34 & t36;
							if !any(&t34) { break; }
							let t37: R<4>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = regs4(t39);
							} else {
								let t43 = i2d811dd0d40d6ed8(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45 = t34 & t44;
							let mut t46: R<2> = t44;
							if any(&t45) {
								let t47: R<4>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = regs4(t49);
								} else {
									let t53 = i2d811dd0d40d6ed8(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ib22974c45b223b2c(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = bsl_r(t45, t58, t46);
							}
							let t59 = t34 & t46;
							{
								let t60 = splat(x15);
								x14 = bsl_r(t59, t60, x14);
							}
							let t61 = t34 & live;
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63 = ceq_r(x14, t18);
						let t64 = t33 & t63;
						{
							let t65 = splat(13u32);
							res = bsl_r(t64, t65, res);
							live = live & !t64;
						}
						let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t20[r])));
						if any(&t66) {
							let t67 = splat(176u32);
							let t68 = t67 * x7;
							x16 = x2 + t68;
							let t69: R<2> = lo(x12);
							let t70 = x16 + t4;
							let t71 = words2(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73 = x14 + t72;
							let t74 = splat(4u32);
							let t75 = x16 + t74;
							let t76 = words2(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78 = x16 + t77;
							let t79 = words2(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81 = x16 + t80;
							let t82 = words2(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84 = x16 + t83;
							let t85 = words2(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87 = x16 + t86;
							let t88 = words2(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89 = x16 + t0;
							let t90 = words2(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92 = x16 + t91;
							let t93 = words2(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(40u32);
							let t95 = x16 + t94;
							let t96 = words2(t95);
							stj_u32(t66, t83, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
							let t97 = splat(24u32);
							let t98 = x16 + t97;
							let t99 = splat64(0u64);
							let t100 = words2(t98);
							stj_u64(t66, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
							let t101 = x7;
							x7 = x7 - t66;
						}
					}
				}
				let t102 = t17 & live;
				let t103 = i13051206617fb895(l, lid0, t102, x0, x11);
				let t104 = i01879d3765351561(l, lid0, t102, x0, x11);
				let t105 = i7dbdae0436ccd8e1(l, lid0, t102, x0, x4, x5, 0i32 != 0, t103, t104);
				x11 = bsl_r(t102, t105, x11);
				t17 = t17 & live;
			}
			if any(&live) {
				let t106 = splat64(0u64);
				x17 = bsl_w(live, t106, x17);
				let t107 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
				let t108 = words2(live);
				for j in 0..8 { if t108[j] != 0 { core::ptr::copy(((t107.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t109 = i57f635dfcafdb72d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = bsl_r(live, t109, x19);
				let mut t110 = live;
				loop {
					let t111 = splat(4294967295u32);
					let t112 = cne_r(x19, t111);
					t110 = t110 & t112;
					if !any(&t110) { break; }
					let mut t113 = Z2;
					x20 = i13051206617fb895(l, lid0, t110, x0, x19);
					x21 = i01879d3765351561(l, lid0, t110, x0, x19);
					let t114 = ge64s(x21, splat64(0i64 as u64));
					let t115 = t110 & !t114;
					let mut t116: R<2> = t114;
					if any(&t115) {
						let t117 = splat64(x1 as usize as u64);
						let t118 = i0384e824da11eec9(l, lid0, t115, x0, t117, x19);
						t116 = bsl_r(t115, t118, t116);
					}
					let t119 = t110 & t116;
					if any(&t119) {
						t113 = t113 | t119;
					}
					let t120: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t113[r])));
					if any(&t120) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = icfb3d2082cf714c9(l, lid0, t120, x0, x4, x5, x20, x21);
						let mut t121 = t120;
						loop {
							let t122 = splat(x23);
							let t123 = clt_r(t122, x24);
							let t124 = t123 & x22;
							t121 = t121 & t124;
							if !any(&t121) { break; }
							let t125 = splat64(x1 as usize as u64);
							let t126 = splat(x23);
							let t127 = ic98e7ffd3d19992c(l, lid0, t121, x0, t125, x4, x5, x19, t126, &mut x25);
							let t128 = splat(1u32);
							let t129 = ceq_r(t127, t128);
							let t130 = t121 & t129;
							let mut t131: R<2> = t129;
							if any(&t130) {
								let t132 = i07d4fc492c7088af(l, lid0, t130, x0, x1, x4, x5, x25);
								t131 = bsl_r(t130, t132, t131);
							}
							let t133 = t121 & t131;
							{
								let t134 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = bsl_r(t133, t134, x22);
							}
							let t135 = t121 & live;
							let t136 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t137 = t120 & x22;
						{
							let t138: R<2> = lo(x20);
							let t139 = shlv64(splat64(1u64), t138);
							let t140 = x17 | t139;
							x17 = bsl_w(t137, t140, x17);
						}
					}
					let t141 = t110 & live;
					let t142 = i57f635dfcafdb72d(l, lid0, t141, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = bsl_r(t141, t142, x19);
				}
				x26 = 0u32;
				let mut t143 = live;
				loop {
					let t144 = splat(x26);
					let t145 = clt_r(t144, x3);
					t143 = t143 & t145;
					if !any(&t143) { break; }
					let mut t146 = Z2;
					let t147 = splat(176u32.wrapping_mul(x26));
					x27 = x2 + t147;
					x28 = t4;
					let t148: R<4>;
					let t149 = bits(&t143);
					if t149.count_ones() <= 2 {
						let t150 = words2(x27);
						let mut t151 = [0u32; 16];
						let mut t152 = t149;
						while t152 != 0 {
							let j = t152.trailing_zeros() as usize;
							t152 &= t152 - 1;
							let t153 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t150[j]);
							let t154: u64 = t153 as u64;
							t151[j] = t154 as u32;
							t151[8 + j] = (t154 >> 32) as u32;
						}
						t148 = regs4(t151);
					} else {
						let t155 = splat64(x1 as usize as u64);
						t148 = i1e933406717761bf(l, lid0, t143, t155, x27);
					}
					x29 = t148;
					x30 = i7dbdae0436ccd8e1(l, lid0, t143, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t156 = t143;
					loop {
						let t157 = splat(4294967295u32);
						let t158 = cne_r(x30, t157);
						t156 = t156 & t158;
						if !any(&t156) { break; }
						let mut t159 = Z2;
						x31 = i13051206617fb895(l, lid0, t156, x0, x30);
						x32 = i01879d3765351561(l, lid0, t156, x0, x30);
						let t160 = ne64(x31, x29);
						let t161 = lt64s(x32, splat64(0i64 as u64));
						let t162 = t160 | t161;
						let t163 = t156 & t162;
						if any(&t163) {
							t159 = t159 | t163;
						}
						let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t159[r])));
						if any(&t164) {
							x33 = 0u32;
							x34 = icfb3d2082cf714c9(l, lid0, t164, x0, x4, x5, x31, x32);
							let mut t165 = t164;
							loop {
								let t166 = splat(x33);
								let t167 = clt_r(t166, x34);
								t165 = t165 & t167;
								if !any(&t165) { break; }
								let mut t168 = Z2;
								let t169 = splat64(x1 as usize as u64);
								let t170 = splat(x33);
								let t171 = ic98e7ffd3d19992c(l, lid0, t165, x0, t169, x4, x5, x30, t170, &mut x35);
								let t172 = splat(1u32);
								let t173 = cne_r(t171, t172);
								let t174 = t165 & t173;
								if any(&t174) {
									t168 = t168 | t174;
								}
								let t175: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t165[r], live[r]), t168[r])));
								if any(&t175) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t176 = t175;
									loop {
										let t177 = splat(x37);
										let t178 = clt_r(t177, x28);
										t176 = t176 & t178;
										if !any(&t176) { break; }
										let t179 = t176 & !x36;
										let mut t180: R<2> = x36;
										if any(&t179) {
											let t181: R<4>;
											let t182 = bits(&t179);
											if t182.count_ones() <= 2 {
												let t183 = words2(x27);
												let mut t184 = [0u32; 16];
												let mut t185 = t182;
												while t185 != 0 {
													let j = t185.trailing_zeros() as usize;
													t185 &= t185 - 1;
													let t186 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t183[j], x37);
													let t187: u64 = t186 as u64;
													t184[j] = t187 as u32;
													t184[8 + j] = (t187 >> 32) as u32;
												}
												t181 = regs4(t184);
											} else {
												let t188 = splat64(x1 as usize as u64);
												let t189 = splat(x37);
												t181 = i7210498683b14960(l, lid0, t179, t188, x27, t189);
											}
											let t190 = eq64(t181, x35);
											t180 = bsl_r(t179, t190, t180);
										}
										x36 = bsl_r(t176, t180, x36);
										let t191 = t176 & live;
										let t192 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t193 = t175 & !x36;
									let mut t194: R<2> = x36;
									if any(&t193) {
										let t195 = i91666255e24c37ca(l, lid0, t193, x0, x4, x5, x29, x35);
										let t196 = !t195;
										t194 = bsl_r(t193, t196, t194);
									}
									let t197 = t175 & t194;
									if any(&t197) {
										t168 = t168 | t197;
									}
									let t198: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t175[r], live[r]), t168[r])));
									if any(&t198) {
										let t199 = x28 + t172;
										let t200 = splat(16u32);
										let t201 = cge_r(t199, t200);
										let t202 = t198 & t201;
										{
											let t203 = splat(2u32);
											res = bsl_r(t202, t203, res);
											live = live & !t202;
										}
										let t204: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t198[r], live[r]), t168[r])));
										if any(&t204) {
											let t205 = splat(48u32);
											let t206 = x27 + t205;
											let t207 = splat(8u32);
											let t208 = t207 * x28;
											let t209 = t206 + t208;
											let t210 = words2(t209);
											stj_u64(t204, x35, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
											let t211 = x28;
											x28 = x28 - t204;
										}
									}
								}
								let t212 = t165 & live;
								let t213 = x33;
								x33 = x33.wrapping_add(1u32);
								t165 = t165 & live;
							}
						}
						let t214 = t156 & live;
						let t215 = i13051206617fb895(l, lid0, t214, x0, x30);
						let t216 = i01879d3765351561(l, lid0, t214, x0, x30);
						let t217 = i7dbdae0436ccd8e1(l, lid0, t214, x0, x4, x5, 0i32 != 0, t215, t216);
						x30 = bsl_r(t214, t217, x30);
						t156 = t156 & live;
					}
					let t218: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t143[r], live[r]), t146[r])));
					if any(&t218) {
						x38 = t4;
						x39 = 0u32;
						let mut t219 = t218;
						loop {
							let t220 = splat(x39);
							let t221 = clt_r(t220, x28);
							t219 = t219 & t221;
							if !any(&t219) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t222 = ic2501c0538e846b5(l, lid0, t219, x0, x4, x5);
							let t223 = words2(t219);
							for j in 0..8 { if t223[j] != 0 { core::ptr::copy(((t222.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = i57f635dfcafdb72d(l, lid0, t219, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t224 = t219;
							loop {
								let t225 = splat(4294967295u32);
								let t226 = cne_r(x42, t225);
								let t227 = !x40;
								let t228 = t226 & t227;
								t224 = t224 & t228;
								if !any(&t224) { break; }
								let t229 = i13051206617fb895(l, lid0, t224, x0, x42);
								let t230 = eq64(t229, x29);
								let t231 = t224 & t230;
								let mut t232: R<2> = t230;
								if any(&t231) {
									let t233 = i01879d3765351561(l, lid0, t231, x0, x42);
									let t234 = ge64s(t233, splat64(0i64 as u64));
									t232 = bsl_r(t231, t234, t232);
								}
								let t235 = t224 & t232;
								let mut t236: R<2> = t232;
								if any(&t235) {
									let t237: R<4>;
									let t238 = bits(&t235);
									if t238.count_ones() <= 2 {
										let t239 = words2(x27);
										let mut t240 = [0u32; 16];
										let mut t241 = t238;
										while t241 != 0 {
											let j = t241.trailing_zeros() as usize;
											t241 &= t241 - 1;
											let t242 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t239[j], x39);
											let t243: u64 = t242 as u64;
											t240[j] = t243 as u32;
											t240[8 + j] = (t243 >> 32) as u32;
										}
										t237 = regs4(t240);
									} else {
										let t244 = splat64(x1 as usize as u64);
										let t245 = splat(x39);
										t237 = i7210498683b14960(l, lid0, t235, t244, x27, t245);
									}
									let t246 = splat64(x1 as usize as u64);
									let t247 = i6f846ffac2ebf84d(l, lid0, t235, x0, t246, x4, x5, x42, t237);
									t236 = bsl_r(t235, t247, t236);
								}
								x40 = bsl_r(t224, t236, x40);
								let t248 = t224 & live;
								let t249 = i57f635dfcafdb72d(l, lid0, t248, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = bsl_r(t248, t249, x42);
							}
							let t250 = !x40;
							let t251 = t219 & t250;
							{
								let t252 = splat(1u32.wrapping_shl(x39 as u32));
								let t253 = x38 | t252;
								x38 = bsl_r(t251, t253, x38);
							}
							let t254 = t219 & live;
							let t255 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t106;
						x44 = t4;
						x45 = t4;
						let mut t256 = Z2;
						let t257 = t218 & x6;
						let t258 = t218 & !x6;
						{
							let t259 = splat(1u32);
							t256 = bsl_r(t257, t259, t256);
						}
						{
							let t260 = cne_r(x38, t4);
							let mut t261 = Z2;
							let t262 = t258 & t260;
							let t263 = t258 & !t260;
							{
								let t264 = splat(1u32);
								t261 = bsl_r(t262, t264, t261);
							}
							{
								t261 = bsl_r(t263, t4, t261);
							}
							let t265 = splat(1u32);
							let t266 = t265 + t261;
							t256 = bsl_r(t258, t266, t256);
						}
						x46 = t256;
						let t267 = cne_r(x38, t4);
						let t268 = t218 & t267;
						if any(&t268) {
							let t269 = ic2501c0538e846b5(l, lid0, t268, x0, x4, x5);
							let t270 = words2(t268);
							for j in 0..8 { if t270[j] != 0 { core::ptr::copy(((t269.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = i57f635dfcafdb72d(l, lid0, t268, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t271 = t268;
							loop {
								let t272 = splat(4294967295u32);
								let t273 = cne_r(x48, t272);
								t271 = t271 & t273;
								if !any(&t271) { break; }
								let mut t274 = Z2;
								x49 = i13051206617fb895(l, lid0, t271, x0, x48);
								let t275: R<2> = lo(x49);
								let t276 = shrv64(x17, t275);
								let t277 = splat(1u32);
								let t278 = lo(t276) & t277;
								let t279 = eq64(cat_w(t278, Z2), splat64(0u64));
								let t280 = t271 & t279;
								if any(&t280) {
									t274 = t274 | t280;
								}
								let t281: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t271[r], live[r]), t274[r])));
								if any(&t281) {
									x50 = 0u32;
									let mut t282 = t281;
									loop {
										let t283 = splat(x50);
										let t284 = clt_r(t283, x28);
										t282 = t282 & t284;
										if !any(&t282) { break; }
										let t285: R<2> = R(core::array::from_fn(|r| vshlq_u32(x38[r], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))));
										let t286 = t285 & t277;
										let t287 = cne_r(t286, t4);
										let t288 = t282 & t287;
										let mut t289: R<2> = t287;
										if any(&t288) {
											let t290: R<4>;
											let t291 = bits(&t288);
											if t291.count_ones() <= 2 {
												let t292 = words2(x27);
												let mut t293 = [0u32; 16];
												let mut t294 = t291;
												while t294 != 0 {
													let j = t294.trailing_zeros() as usize;
													t294 &= t294 - 1;
													let t295 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t292[j], x50);
													let t296: u64 = t295 as u64;
													t293[j] = t296 as u32;
													t293[8 + j] = (t296 >> 32) as u32;
												}
												t290 = regs4(t293);
											} else {
												let t297 = splat64(x1 as usize as u64);
												let t298 = splat(x50);
												t290 = i7210498683b14960(l, lid0, t288, t297, x27, t298);
											}
											let t299 = splat64(x1 as usize as u64);
											let t300 = i2e9e1a21b568a077(l, lid0, t288, x0, t299, x4, x5, x48, t290);
											t289 = bsl_r(t288, t300, t289);
										}
										let t301 = t282 & t289;
										{
											let t302: R<2> = lo(x49);
											let t303 = shlv64(splat64(1u64), t302);
											let t304 = x43 | t303;
											x43 = bsl_w(t301, t304, x43);
										}
										let t305 = t282 & live;
										let t306 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t307 = t271 & live;
								let t308 = i57f635dfcafdb72d(l, lid0, t307, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = bsl_r(t307, t308, x48);
							}
							x51 = t106;
							let mut t309 = t268;
							loop {
								let t310 = !x51;
								let t311 = x43 & t310;
								let t312 = ne64(t311, splat64(0u64));
								t309 = t309 & t312;
								if !any(&t309) { break; }
								let mut t313 = Z2;
								let t314 = !x51;
								let t315 = x43 & t314;
								let t316: R<2>;
								let t317 = bits(&t309);
								if t317.count_ones() <= 2 {
									let t318 = words4(t315);
									let mut t319 = [0u32; 8];
									let mut t320 = t317;
									while t320 != 0 {
										let j = t320.trailing_zeros() as usize;
										t320 &= t320 - 1;
										let t321 = i45d40a537f1db57c(l, lid0, splat(u32::MAX), (t318[8 + j] as u64) << 32 | t318[j] as u64);
										t319[j] = t321;
									}
									t316 = regs2(t319);
								} else {
									t316 = i652df109aec80a27(l, lid0, t309, t315);
								}
								x52 = t316;
								let t322: R<2> = lo(x52);
								let t323 = shlv64(splat64(1u64), t322);
								let t324 = x51 | t323;
								x51 = bsl_w(t309, t324, x51);
								let t325 = splat(4294967295u32);
								x53 = t325;
								let t326 = ic2501c0538e846b5(l, lid0, t309, x0, x4, x5);
								let t327 = words2(t309);
								for j in 0..8 { if t327[j] != 0 { core::ptr::copy(((t326.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = i57f635dfcafdb72d(l, lid0, t309, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t328 = t309;
								loop {
									let t329 = cne_r(x55, t325);
									let t330 = ceq_r(x53, t325);
									let t331 = t329 & t330;
									t328 = t328 & t331;
									if !any(&t328) { break; }
									let t332 = i13051206617fb895(l, lid0, t328, x0, x55);
									let t333: R<2> = lo(x52);
									let t334 = eq64(t332, cat_w(t333, Z2));
									let t335 = t328 & t334;
									let mut t336: R<2> = t334;
									if any(&t335) {
										let t337 = i01879d3765351561(l, lid0, t335, x0, x55);
										let t338 = eq64(t337, splat64(((-1i32) as i64) as u64));
										t336 = bsl_r(t335, t338, t336);
									}
									let t339 = t328 & t336;
									{
										x53 = bsl_r(t339, x55, x53);
									}
									let t340 = t328 & live;
									let t341 = i57f635dfcafdb72d(l, lid0, t340, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = bsl_r(t340, t341, x55);
								}
								let t342 = ceq_r(x53, t325);
								let t343 = t309 & t342;
								if any(&t343) {
									t313 = t313 | t343;
								}
								let t344: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t309[r], live[r]), t313[r])));
								if any(&t344) {
									x56 = 0u32;
									let t345 = cat_w(lo(x52), Z2);
									let t346 = splat64(((-1i32) as i64) as u64);
									x57 = icfb3d2082cf714c9(l, lid0, t344, x0, x4, x5, t345, t346);
									let mut t347 = t344;
									loop {
										let t348 = splat(x56);
										let t349 = clt_r(t348, x57);
										t347 = t347 & t349;
										if !any(&t347) { break; }
										let mut t350 = Z2;
										let t351 = splat64(x1 as usize as u64);
										let t352 = splat(x56);
										let t353 = ic98e7ffd3d19992c(l, lid0, t347, x0, t351, x4, x5, x53, t352, &mut x58);
										let t354 = splat(1u32);
										let t355 = cne_r(t353, t354);
										let t356 = t347 & t355;
										if any(&t356) {
											t350 = t350 | t356;
										}
										let t357: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t347[r], live[r]), t350[r])));
										if any(&t357) {
											let t358 = ic2501c0538e846b5(l, lid0, t357, x0, x4, x5);
											let t359 = words2(t357);
											for j in 0..8 { if t359[j] != 0 { core::ptr::copy(((t358.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = i57f635dfcafdb72d(l, lid0, t357, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t360 = t357;
											loop {
												let t361 = cne_r(x60, t325);
												t360 = t360 & t361;
												if !any(&t360) { break; }
												x61 = i13051206617fb895(l, lid0, t360, x0, x60);
												let t362: R<2> = lo(x61);
												let t363 = shrv64(x17, t362);
												let t364 = lo(t363) & t354;
												let t365 = ne64(cat_w(t364, Z2), splat64(0u64));
												let t366: R<2> = lo(x61);
												let t367 = shrv64(x43, t366);
												let t368 = lo(t367) & t354;
												let t369 = eq64(cat_w(t368, Z2), splat64(0u64));
												let t370 = t365 & t369;
												let t371 = t360 & t370;
												let mut t372: R<2> = t370;
												if any(&t371) {
													let t373 = splat64(x1 as usize as u64);
													let t374 = i2e9e1a21b568a077(l, lid0, t371, x0, t373, x4, x5, x60, x58);
													t372 = bsl_r(t371, t374, t372);
												}
												let t375 = t360 & t372;
												{
													let t376: R<2> = lo(x61);
													let t377 = shlv64(splat64(1u64), t376);
													let t378 = x43 | t377;
													x43 = bsl_w(t375, t378, x43);
												}
												let t379 = t360 & live;
												let t380 = i57f635dfcafdb72d(l, lid0, t379, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = bsl_r(t379, t380, x60);
											}
										}
										let t381 = t347 & live;
										let t382 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t383 = t268;
							loop {
								let t384 = splat(x62);
								let t385 = clt_r(t384, x28);
								t383 = t383 & t385;
								if !any(&t383) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t386 = ic2501c0538e846b5(l, lid0, t383, x0, x4, x5);
								let t387 = words2(t383);
								for j in 0..8 { if t387[j] != 0 { core::ptr::copy(((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = i57f635dfcafdb72d(l, lid0, t383, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t388 = t383;
								loop {
									let t389 = splat(4294967295u32);
									let t390 = cne_r(x65, t389);
									let t391 = !x63;
									let t392 = t390 & t391;
									t388 = t388 & t392;
									if !any(&t388) { break; }
									let t393 = i01879d3765351561(l, lid0, t388, x0, x65);
									let t394 = lt64s(t393, splat64(0i64 as u64));
									let t395 = t388 & t394;
									let mut t396: R<2> = t394;
									if any(&t395) {
										let t397 = i13051206617fb895(l, lid0, t395, x0, x65);
										let t398: R<2> = lo(t397);
										let t399 = shrv64(x43, t398);
										let t400 = splat(1u32);
										let t401 = lo(t399) & t400;
										let t402 = ne64(cat_w(t401, Z2), splat64(0u64));
										t396 = bsl_r(t395, t402, t396);
									}
									let t403 = t388 & t396;
									let mut t404: R<2> = t396;
									if any(&t403) {
										let t405: R<4>;
										let t406 = bits(&t403);
										if t406.count_ones() <= 2 {
											let t407 = words2(x27);
											let mut t408 = [0u32; 16];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t407[j], x62);
												let t411: u64 = t410 as u64;
												t408[j] = t411 as u32;
												t408[8 + j] = (t411 >> 32) as u32;
											}
											t405 = regs4(t408);
										} else {
											let t412 = splat64(x1 as usize as u64);
											let t413 = splat(x62);
											t405 = i7210498683b14960(l, lid0, t403, t412, x27, t413);
										}
										let t414 = splat64(x1 as usize as u64);
										let t415 = i6f846ffac2ebf84d(l, lid0, t403, x0, t414, x4, x5, x65, t405);
										t404 = bsl_r(t403, t415, t404);
									}
									x63 = bsl_r(t388, t404, x63);
									let t416 = t388 & live;
									let t417 = i57f635dfcafdb72d(l, lid0, t416, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = bsl_r(t416, t417, x65);
								}
								let t418 = t383 & x63;
								{
									let t419 = splat(1u32.wrapping_shl(x62 as u32));
									let t420 = x44 | t419;
									x44 = bsl_r(t418, t420, x44);
								}
								let t421 = t383 & live;
								let t422 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t423 = !x44;
							let t424 = x38 & t423;
							let t425 = cne_r(t424, t4);
							let t426 = t268 & t425;
							{
								let t427 = splat(14u32);
								res = bsl_r(t426, t427, res);
								live = live & !t426;
							}
							let t428: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t268[r], live[r]), t146[r])));
							if any(&t428) {
								let t429 = splat(1u32);
								x45 = bsl_r(t428, t429, x45);
								let t430 = !x6;
								let t431 = t428 & t430;
								if any(&t431) {
									let t432 = ic2501c0538e846b5(l, lid0, t431, x0, x4, x5);
									let t433 = words2(t431);
									for j in 0..8 { if t433[j] != 0 { core::ptr::copy(((t432.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = i57f635dfcafdb72d(l, lid0, t431, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t434 = t431;
									loop {
										let t435 = splat(4294967295u32);
										let t436 = cne_r(x67, t435);
										t434 = t434 & t436;
										if !any(&t434) { break; }
										let t437 = i01879d3765351561(l, lid0, t434, x0, x67);
										let t438 = lt64s(t437, splat64(0i64 as u64));
										let t439 = t434 & t438;
										let mut t440: R<2> = t438;
										if any(&t439) {
											let t441 = i13051206617fb895(l, lid0, t439, x0, x67);
											let t442: R<2> = lo(t441);
											let t443 = shrv64(x43, t442);
											let t444 = lo(t443) & t429;
											let t445 = ne64(cat_w(t444, Z2), splat64(0u64));
											t440 = bsl_r(t439, t445, t440);
										}
										let t446 = t434 & t440;
										let mut t447: R<2> = t440;
										if any(&t446) {
											let t448 = splat64(a1 as usize as u64);
											let t449 = splat(a0);
											let t450 = splat(4u32);
											let t451 = ib22974c45b223b2c(l, lid0, t446, t448, t449, x67, t450);
											let t452: R<2>;
											let t453 = bits(&t446);
											if t453.count_ones() <= 2 {
												let t454 = words4(t451);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t454[8 + j] as u64) << 32 | t454[j] as u64) as i64);
													t455[j] = if t457 { u32::MAX } else { 0 };
												}
												t452 = regs2(t455);
											} else {
												let t458 = splat64(x1 as usize as u64);
												t452 = i8b09ae887d7f6382(l, lid0, t446, t458, t451);
											}
											let t459 = !t452;
											t447 = bsl_r(t446, t459, t447);
										}
										let t460 = t434 & t447;
										{
											let t461 = x45;
											x45 = x45 - t460;
										}
										let t462 = t434 & live;
										let t463 = i57f635dfcafdb72d(l, lid0, t462, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = bsl_r(t462, t463, x67);
									}
								}
							}
						}
						let t464: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t218[r], live[r]), t146[r])));
						if any(&t464) {
							let t465 = ic2501c0538e846b5(l, lid0, t464, x0, x4, x5);
							let t466 = words2(t464);
							for j in 0..8 { if t466[j] != 0 { core::ptr::copy(((t465.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t467 = !x6;
							let t468 = t464 & t467;
							if any(&t468) {
								x69 = i57f635dfcafdb72d(l, lid0, t468, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t469 = t468;
								loop {
									let t470 = splat(4294967295u32);
									let t471 = cne_r(x69, t470);
									t469 = t469 & t471;
									if !any(&t469) { break; }
									let t472 = i13051206617fb895(l, lid0, t469, x0, x69);
									let t473 = eq64(t472, x29);
									let t474 = t469 & t473;
									let mut t475: R<2> = t473;
									if any(&t474) {
										let t476 = i01879d3765351561(l, lid0, t474, x0, x69);
										let t477 = ge64s(t476, splat64(0i64 as u64));
										t475 = bsl_r(t474, t477, t475);
									}
									let t478 = t469 & t475;
									let mut t479: R<2> = t475;
									if any(&t478) {
										let t480 = splat64(a1 as usize as u64);
										let t481 = splat(a0);
										let t482 = splat(4u32);
										let t483 = ib22974c45b223b2c(l, lid0, t478, t480, t481, x69, t482);
										let t484: R<2>;
										let t485 = bits(&t478);
										if t485.count_ones() <= 2 {
											let t486 = words4(t483);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t486[8 + j] as u64) << 32 | t486[j] as u64) as i64);
												t487[j] = if t489 { u32::MAX } else { 0 };
											}
											t484 = regs2(t487);
										} else {
											let t490 = splat64(x1 as usize as u64);
											t484 = i8b09ae887d7f6382(l, lid0, t478, t490, t483);
										}
										let t491 = !t484;
										t479 = bsl_r(t478, t491, t479);
									}
									let t492 = t469 & t479;
									{
										let t493 = x46;
										x46 = x46 - t492;
									}
									let t494 = t469 & live;
									let t495 = i57f635dfcafdb72d(l, lid0, t494, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = bsl_r(t494, t495, x69);
								}
							}
							let t496: R<2>;
							let t497 = bits(&t464);
							if t497.count_ones() <= 2 {
								let t498 = words2(x27);
								let mut t499 = [0u32; 8];
								let mut t500 = t497;
								while t500 != 0 {
									let j = t500.trailing_zeros() as usize;
									t500 &= t500 - 1;
									let t501 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t498[j], 4u32);
									t499[j] = t501;
								}
								t496 = regs2(t499);
							} else {
								let t502 = splat64(x1 as usize as u64);
								t496 = i1d6107b802806e0e(l, lid0, t464, t502, x27, 4u32);
							}
							x70 = t496;
							let t503 = !x6;
							let t504 = splat(3u32);
							let t505 = ceq_r(x70, t504);
							let t506 = splat(4u32);
							let t507 = ceq_r(x70, t506);
							let t508 = t505 | t507;
							let t509 = t503 & t508;
							let t510 = t464 & t509;
							{
								let t511 = x46;
								x46 = x46 - t510;
							}
							let t512 = splat(12u32);
							let t513 = x27 + t512;
							let t514 = words2(t513);
							stj_u32(t464, x28, |j| (x1 as *mut u8).add(t514[j] as usize * 1));
							let t515 = splat(16u32);
							let t516 = x27 + t515;
							let t517 = words2(t516);
							stj_u32(t464, x44, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
							let t518 = splat(20u32);
							let t519 = x27 + t518;
							let t520 = words2(t519);
							stj_u32(t464, x38, |j| (x1 as *mut u8).add(t520[j] as usize * 1));
							let t521 = x27 + t0;
							let t522 = words2(t521);
							stj_u32(t464, x45, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
							let t523 = splat(36u32);
							let t524 = x27 + t523;
							let t525 = words2(t524);
							stj_u32(t464, x46, |j| (x1 as *mut u8).add(t525[j] as usize * 1));
							let t526 = splat(24u32);
							let t527 = x27 + t526;
							let t528 = words2(t527);
							stj_u64(t464, x43, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						}
					}
					let t529 = t143 & live;
					let t530 = x26;
					x26 = x26.wrapping_add(1u32);
					t143 = t143 & live;
				}
				if any(&live) {
					res = bsl_r(live, t4, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i5233f7820f650106(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `phase_gone`.
pub(super) unsafe fn i5252260cdb397e23(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = ic7aab19cdb1ec431(l, lid0, live, t4, 24u32, t6, t8);
	let t10: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t11 = t9 + t10;
	let t12: R<2> = lo(t11);
	let t13 = t2 + cat_w(t12, Z2);
	x4 = lda_u32(t13, live);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = t18 * x4;
	let t20 = t17 + t19;
	let t21: R<2> = lo(t20);
	let t22 = t15 + cat_w(t21, Z2);
	let t23 = lda_u32(t22, live);
	let t24 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, t23);
	let t25 = iota(0u32);
	let t26 = ix_on(live, t25);
	x5_0 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t26, 24);
	let t27 = ix_on(live, t25);
	x5_16 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(16) as *const u8, t27, 24);
	let t28 = ix_on(live, t25);
	x5_20 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(20) as *const u8, t28, 24);
	let t29 = iota(x3);
	x6 = t29 - x5_0;
	let t30 = cge_r(x6, x5_16);
	let t31 = live & t30;
	{
		live = live & !t31;
	}
	if any(&live) {
		let t32 = ieae8c45a690e4b58(l, lid0, live, x2);
		let t33 = x5_20 + x6;
		let t34 = i0f6d88e9c69bd92b(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		let t35 = splat(t32);
		icebc6bd4484b74ed(l, lid0, live, x2, t35, t33, 0u32, t34);
		let t36 = ieae8c45a690e4b58(l, lid0, live, x2);
		let t37 = x5_20 + x6;
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = ix_on(live, t0);
		let t41 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t40, 64);
		let t42 = t18 * x4;
		let t43 = t41 + t42;
		let t44: R<2> = lo(t43);
		let t45 = t39 + cat_w(t44, Z2);
		let t46 = lda_u32(t45, live);
		let t47 = splat(t36);
		let t48 = cat_w(lo(t46), Z2);
		icebc6bd4484b74ed(l, lid0, live, x2, t47, t37, 1u32, t48);
	}
}

/// `wave_map_scan_items_inner`.
pub(super) unsafe fn i5277d2d70a15220b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie458b994a8d47fab(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie458b994a8d47fab(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_write_items_n`.
#[inline]
pub(super) unsafe fn i5291b4b61331818a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_sign`.
#[inline]
pub(super) unsafe fn i529b6981f76f2f69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_hex`.
pub(super) unsafe fn i529bc149396b3b04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = t6 & live;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x1 + t8;
		let t10 = x1;
		x1 = t9;
	}
	let t11 = ceq_r(x1, x2);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14 = clt_r(x1, x2);
		t13 = t13 & t14;
		if !any(&t13) { break; }
		let t15: R<2> = lo(x1);
		let t16 = x0 + cat_w(t15, Z2);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18 = x4 - t17;
		let t19 = splat(10u32);
		let t20 = clt_r(t18, t19);
		let mut t21 = Z2;
		let t22 = t13 & t20;
		let t23 = t13 & !t20;
		{
			let t24 = x4 - t17;
			t21 = bsl_r(t22, t24, t21);
		}
		{
			let t25 = splat(32u32);
			let t26 = x4 | t25;
			let t27 = splat(97u32);
			let t28 = t26 - t27;
			let t29 = splat(6u32);
			let t30 = clt_r(t28, t29);
			let mut t31 = Z2;
			let t32 = t23 & t30;
			let t33 = t23 & !t30;
			{
				let t34 = x4 | t25;
				let t35 = t34 - t27;
				let t36 = t35 + t19;
				t31 = bsl_r(t32, t36, t31);
			}
			{
				let t37 = splat(16u32);
				t31 = bsl_r(t33, t37, t31);
			}
			t21 = bsl_r(t23, t31, t21);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39 = ceq_r(x5, t38);
		let t40 = t39 & t13;
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = bsl_r(t13, t41, res);
			live = live & !t13;
		}
		let t42 = t13 & live;
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<2> = lo(x5);
			let t45 = t43 + cat_w(t44, Z2);
			x3 = bsl_w(t13, t45, x3);
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47 = t46 & t13;
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = bsl_r(t13, t48, res);
				live = live & !t13;
			}
		}
		let t49 = t13 & live;
		let t50 = splat(1u32);
		let t51 = x1 + t50;
		let t52 = x1;
		x1 = t51;
		t13 = t13 & live;
	}
	if any(&live) {
		let t53: R<2> = lo(x3);
		res = bsl_r(live, t53, res);
		return res;
	}
	res
}

/// `rr_child`.
pub(super) unsafe fn i52a52a764aff6ca5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = iea4eee967b6b08c6(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = regs2(t7);
		} else {
			t3 = ifba2ebb051417312(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words2(x1);
			let t18 = words2(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = regs2(t19);
		} else {
			t14 = i2ee9ccd76df894b7(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `wv_first`.
pub(super) unsafe fn i52ad3dd8484a4ae0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4 = ceq_r(x1, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), t8[j]);
					t9[j] = vgetq_lane_u32::<0>(t11[0]);
				}
				t6 = regs2(t9);
			} else {
				let t12 = iota(x0i);
				let t13: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(176))));
				let t14: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(176))));
				let t15 = cat_w(lo(t13), lo(t14));
				let t16 = splat64(x0b as usize as u64) + t15;
				let t17 = cat_w(lo(t16), hi(t16));
				t6 = iea4eee967b6b08c6(l, lid0, t5, t17, x2);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t18 = splat(3u32);
			let t19 = ceq_r(x1, t18);
			let t20 = live & t19;
			{
				let t21 = Z2;
				res = bsl_r(t20, t21, res);
				live = live & !t20;
			}
			if any(&live) {
				let t22 = splat(4294967295u32);
				res = bsl_r(live, t22, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i52b2d9e8950f5c65(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x1[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x1[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = ib6e985dd9d3ad122(l, lid0, live, t4);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i52ed38ac1854ad4a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = iafd14c18336caf38(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = icc0936314fd6ce59(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i225409e879c226f2(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<2> = lo(x3);
	x7 = t13 & x6;
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = t14 & t15;
		if !any(&t14) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<2>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = words4(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = ib6e985dd9d3ad122(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z2;
		let t27 = ceq_r(x8, t26);
		let t28 = t14 & t27;
		{
			let t29 = splat(0i32 as u32);
			res = bsl_r(t28, t29, res);
			live = live & !t28;
		}
		let t30 = t14 & live;
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[r])));
				t31 = t31 & t32;
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36 = x8 - t35;
				let t37: R<4>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t34);
					let t40 = words2(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = regs4(t41);
				} else {
					let t45 = splat(x10);
					t37 = i1c5ec8f209decd30(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = iafd14c18336caf38(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = bsl_r(t31, t48, x9);
				let t49 = t31 & live;
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51 = t30 & x9;
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<2>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = words4(t53);
					let t57 = words2(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = regs2(t58);
				} else {
					t54 = i52b2d9e8950f5c65(l, lid0, t51, t53, x7);
				}
				res = bsl_r(t51, t54, res);
				live = live & !t51;
			}
		}
		let t61 = t14 & live;
		let t62 = splat(1u32);
		let t63 = x7 + t62;
		x7 = t63 & x6;
		t14 = t14 & live;
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn i530d280061fd4d3c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), uint32x4x2_t(t16[0], t16[2]));
			vst2q_u32((t17 as *mut u32).add(8), uint32x4x2_t(t16[1], t16[3]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `sk_group_add_own_rows`.
pub(super) unsafe fn i534d534daf1d6f4c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = ic4013653012b2b21(l, lid0, live, x1, x5, x2);
		i4a2554bc7fe884ec(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `wv_chain_at`.
#[inline]
pub(super) unsafe fn i5360d3009e6c665d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `fx_rounds_own`.
pub(super) unsafe fn i538abeb2673e5b59(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id4c9475ce4c77bbc(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 56);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t1 & t6;
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 56);
		let t12 = splat(8u32);
		let t13 = t11 * t12;
		let t14 = t13 + x3;
		let t15: R<2>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = regs2(t19);
		} else {
			t15 = i8012ae76150c141c(l, lid0, t8, x0, t14);
		}
		t9 = bsl_r(t8, t15, t9);
	}
	let mut t22 = Z2;
	let t23 = live & t9;
	let t24 = live & !t9;
	{
		t22 = bsl_r(t23, x3, t22);
	}
	{
		t22 = bsl_r(t24, t0, t22);
	}
	res = t22;
	return res;
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i53c6808f93654530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `chains_measure_items_n`.
#[inline]
pub(super) unsafe fn i53e43d0442c555f7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i96dd00cb5a01aa24(l, lid0, live, arg0, x2);
	return res;
}

/// `chains_aggs_items_inner`.
pub(super) unsafe fn i53f0b13d1e7a4b7c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i11fed967f1e130ac(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i11fed967f1e130ac(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `entry_col`.
#[inline]
pub(super) unsafe fn i5420a553dc7525b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `ch_chain_reads`.
pub(super) unsafe fn i54265ec15f3c96b8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(48u32);
	x3 = x1 + t0;
	x4 = 0u32;
	let t1 = splat(24u32);
	let t2 = x1 + t1;
	let t3 = ix_on(live, t2);
	x5 = ld_u32(x0 as *const u8, t3, 1);
	let mut t4 = live;
	loop {
		let t5 = splat(x4);
		let t6 = clt_r(t5, x5);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let t7 = splat(4u32);
		let t8 = x3 + t7;
		let t9 = ix_on(t4, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11 = splat(x2);
		let t12 = ceq_r(t10, t11);
		let t13 = splat(12u32);
		let t14 = x3 + t13;
		let t15 = ix_on(t4, t14);
		let t16 = ld_u32(x0 as *const u8, t15, 1);
		let t17 = splat(255u32);
		let t18 = t16 & t17;
		let t19 = ceq_r(t18, t17);
		let t20 = t12 & t19;
		let t21 = t20 & t4;
		if any(&t21) {
			let t22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t22, res);
			live = live & !t4;
		}
		let t23 = t4 & live;
		if any(&t23) {
			let t24 = splat(8u32);
			let t25 = x3 + t24;
			let t26 = ix_on(t4, t25);
			let t27 = ld_u32(x0 as *const u8, t26, 1);
			let t28 = t7 * t27;
			let t29 = t24 + t28;
			let t30 = t7 * t29;
			x3 = x3 + t30;
		}
		let t31 = t4 & live;
		let t32 = x4;
		x4 = x4.wrapping_add(1u32);
		t4 = t4 & live;
	}
	if any(&live) {
		let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t33, res);
		return res;
	}
	res
}

/// `enc_raw`.
pub(super) unsafe fn i542d66b5a4a13bb3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 32);
		let t8 = t7 + x2;
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t9, 32);
		let t11 = i31d6201456b8d01e(l, lid0, t5, x0b, x0i, t8, t10);
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x1b as *const u8, t12, 32);
		let t14 = splat(1u32);
		let t15 = ceq_r(t13, t14);
		let t16 = live & t15;
		if any(&t16) {
			let t17 = ix_on(t16, t0);
			let t18 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t17, 32);
			let t19: R<2>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let t21 = words2(t18);
				let t22 = words2(x2);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i967436cbfc3fcbf8(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192)), t21[j], t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i886b844b8c7216c4(l, lid0, t16, x0b, x0i, t18, x2);
			}
			let t26 = iota(x0i);
			let t27 = ix_on(t16, t26);
			let t28 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t27, 192);
			let t29 = ix_on(t16, t0);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 32);
			let t31: R<2>;
			let t32 = bits(&t16);
			if t32.count_ones() <= 2 {
				let t33 = words4(t28);
				let t34 = words2(t30);
				let mut t35 = [0u32; 8];
				let mut t36 = t32;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
					t35[j] = t37;
				}
				t31 = regs2(t35);
			} else {
				t31 = i01c3737e505defc3(l, lid0, t16, t28, t30);
			}
			let t38 = i31d6201456b8d01e(l, lid0, t16, x0b, x0i, t19, t31);
			res = bsl_w(t16, t38, res);
			live = live & !t16;
		}
		if any(&live) {
			let t39 = ix_on(live, t0);
			let t40 = ld_u32(x1b as *const u8, t39, 32);
			let t41 = splat(2u32);
			let t42 = ceq_r(t40, t41);
			let t43 = live & t42;
			if any(&t43) {
				let t44 = ix_on(t43, t0);
				let t45 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t44, 32);
				let t46: R<2>;
				let t47 = bits(&t43);
				if t47.count_ones() <= 2 {
					let t48 = words2(t45);
					let t49 = words2(x2);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i967436cbfc3fcbf8(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192)), t48[j], t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					t46 = i886b844b8c7216c4(l, lid0, t43, x0b, x0i, t45, x2);
				}
				let t53 = cat_w(lo(t46), Z2);
				res = bsl_w(t43, t53, res);
				live = live & !t43;
			}
			if any(&live) {
				let t54 = ix_on(live, t0);
				let t55 = ld_u32(x1b as *const u8, t54, 32);
				let t56 = splat(3u32);
				let t57 = ceq_r(t55, t56);
				let t58 = live & t57;
				if any(&t58) {
					let t59 = iota(x0i);
					let t60 = ix_on(t58, t59);
					let t61 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t60, 192);
					let t62 = ix_on(t58, t59);
					let t63 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t62, 192);
					let t64 = ix_on(t58, t0);
					let t65 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t64, 32);
					let t66 = ix_on(t58, t59);
					let t67 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t66, 192);
					let t68 = t65 * t67;
					let t69 = t68 + x2;
					let t70 = splat(8u32);
					let t71 = t70 * t69;
					let t72 = t63 + t71;
					let t73: R<2> = lo(t72);
					let t74 = t61 + cat_w(t73, Z2);
					let t75 = lda_u64(t74, t58);
					res = bsl_w(t58, t75, res);
					live = live & !t58;
				}
				if any(&live) {
					let t76 = iota(x0i);
					let t77 = ix_on(live, t76);
					let t78 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t77, 192);
					let t79 = ix_on(live, t76);
					let t80 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(52u64 as usize) as *const u8, t79, 192);
					let t81 = ix_on(live, t0);
					let t82 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t81, 32);
					let t83 = ix_on(live, t76);
					let t84 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t83, 192);
					let t85 = t84 + t14;
					let t86 = t82 * t85;
					let t87 = t86 + x2;
					let t88 = splat(4u32);
					let t89 = t88 * t87;
					let t90 = t80 + t89;
					let t91: R<2> = lo(t90);
					let t92 = t78 + cat_w(t91, Z2);
					let t93 = lda_u32(t92, live);
					let t94 = cat_w(lo(t93), Z2);
					res = bsl_w(live, t94, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `enc_min`.
#[inline]
pub(super) unsafe fn i5448c2ef59dd0f74(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

