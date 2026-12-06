//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `bloom_x`.
pub(super) unsafe fn i189b1b28db1003b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i19132b0e8a26624e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			id21142a358a56325(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i4367f4c19bc20b8b(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if794bd387916a327(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i14b5bebec700f947(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `rl_col`.
pub(super) unsafe fn i193d88961943e24a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac98e9ce7091c25a(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, x2, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = Z2;
		let t5 = ceq_r(x2, t4);
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_r(t7, t4, t6);
		}
		{
			let t9 = ceq_r(x2, t1);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				t10 = bsl_r(t11, t1, t10);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = bsl_r(t12, t13, t10);
			}
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn i1950c1a1ef5ec05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `house_places`.
#[inline]
pub(super) unsafe fn i1985c62cc6a5e372(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i199232165f3975d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = i447ab9bd3e9051b0(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(9u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i19ab2297ca75ab39(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic2e6caaa621da007(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i19c8965c019fef68(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9bda76ae1cb2a1d6(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i19d308f22aa905f3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i274cd0016b877be9(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = regs2(t9);
		} else {
			t7 = i96b558282f053098(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words2(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z2;
		let t16 = words2(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19 = ceq_r(t18, t15);
		let t20 = t6 & t19;
		{
			let t21 = splat((-1i32) as u32);
			res = bsl_r(t20, t21, res);
			live = live & !t20;
		}
		let t22 = t6 & live;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26 = ceq_r(t24, t25);
			let t27 = t22 & t26;
			{
				let t28 = splat((-2i32) as u32);
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35 = t32 + t34;
		let t36 = words2(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38 = t37 * t33;
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t30[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[r], vdupq_n_u32(31)))))));
		let t40 = splat(255u32);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i19d93625fe46e577(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ief9a5e5d927dcf60(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = id32b86ce211559fa(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i19f6ee631142a583(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1i);
	let t1 = splat64(x0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t0, Z2);
	res = cat_w(lo(t1), hi(t1));
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i19fcaa672e9c3893(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `wn_nearer`.
pub(super) unsafe fn i1a17f54535bbaa2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(3u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = lt64s(x1, x2);
		let t6: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t5[r])));
		t2 = bsl_r(t3, t6, t2);
	}
	{
		let t7 = lt64s(x2, x1);
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t7[r])));
		t2 = bsl_r(t4, t8, t2);
	}
	res = tst_r(t2, t2);
	return res;
}

/// `chains_names_items_inner`.
pub(super) unsafe fn i1a1f824f07bb4a0c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie72d2c5fae4a2480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie72d2c5fae4a2480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_kills`.
pub(super) unsafe fn i1a23bb16be0aab74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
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
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			i2dbb1acd05ccc691(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `rl_find`.
pub(super) unsafe fn i1a46d011370c78c3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<2>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i9edaac871c6884e8(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12 = clt_r(t11, t5);
			t4 = t4 & t12;
			if !any(&t4) { break; }
			let t13: R<2>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = words4(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = regs2(t16);
			} else {
				let t19 = splat(x2);
				t13 = iac98e9ce7091c25a(l, lid0, t4, x0, t19, 0u32);
			}
			let t20 = ceq_r(t13, x1);
			let t21 = t4 & t20;
			{
				let t22 = splat(x2);
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23 = t4 & live;
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_wsettle`.
#[inline(never)]
pub(super) unsafe fn i1a6381e4a54433bc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<4>, x9: R<2>, x10: R<2>, x11: R<2>, x12b: *const u8, x12i: u32, x13: u32, x14: u32, x15: u32) -> R<2> {
	let [mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x25] = [Z2; 7];
	let [mut x19, mut x23, mut x24] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x16 = i08e38a77fef2062d(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, x11, x14, x15);
	let t0 = iota(x12i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x12b.wrapping_add(16u64 as usize) as *const u8, t3, 24);
	x17 = id1dd27dd623ef410(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, t2, t4, x14, x15);
	let t5 = ix_on(live, t0);
	x18 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t5, 24);
	x19 = if210923c833f34ea(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x9, x10, x18);
	let t6 = i398b978bd722342d(l, lid0, live, x7, x16);
	let t7 = splat(1u32);
	let t8 = x18 + t7;
	let t9 = t8 + t7;
	let t10 = splat(8u32);
	let t11 = t10 * t9;
	let t12 = t6 + t11;
	let t13 = cat_w(lo(x17), Z2);
	let t14 = words2(t12);
	stj_u64(live, t13, |j| (x7 as *mut u8).add(t14[j] as usize * 1));
	let t15 = splat64(x6 as usize as u64);
	let t16 = splat(3u32);
	let t17 = i3440cf059c1b5924(l, lid0, live, t15, x9, t16);
	let t18 = splat(1879048190u32);
	let t19 = words2(t17);
	stj_u32(live, t18, |j| (x6 as *mut u8).add(t19[j] as usize * 1));
	let t20 = i5b5f1786a106057f(l, lid0, live, x7, x17);
	let t21 = x18 + t7;
	let t22 = t10 * t21;
	let t23 = t20 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x7 as *const u8, t24, 1);
	let t26 = shr64(t25, 32u64 as u32);
	x20 = lo(t26);
	let t27 = splat(4u32);
	let t28 = t27 * x16;
	let t29 = t28 + t7;
	let t30 = t27 * t29;
	let t31 = splat(384u32);
	let t32 = t31 + t30;
	let t33 = ix_on(live, t32);
	x21 = ld_u32(x7 as *const u8, t33, 1);
	let t34 = Z2;
	let t35 = cgt_r(x20, t34);
	let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 != 5u32 { u32::MAX } else { 0 }), t35[r])));
	let t37 = live & t36;
	let mut t38: R<2> = t36;
	if any(&t37) {
		let t39 = ix_on(t37, t0);
		let t40 = ld_u32(x12b as *const u8, t39, 24);
		let t41: R<2>;
		let t42 = bits(&t37);
		if t42.count_ones() <= 2 {
			let t43 = words2(x17);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x7, t43[j]);
				t44[j] = t46;
			}
			t41 = regs2(t44);
		} else {
			t41 = i5b5f1786a106057f(l, lid0, t37, x7, x17);
		}
		let t47 = x18 + t16;
		let t48 = t10 * t47;
		let t49 = t41 + t48;
		let t50 = ix_on(t37, t49);
		let t51 = ld_u64(x7 as *const u8, t50, 1);
		let t52: R<2>;
		let t53 = bits(&t37);
		if t53.count_ones() <= 2 {
			let t54 = words2(t40);
			let t55 = words4(t51);
			let t56 = words4(x19);
			let mut t57 = [0u32; 8];
			let mut t58 = t53;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i088676441a878bd2(l, lid0, splat(u32::MAX), t54[j], ((t55[8 + j] as u64) << 32 | t55[j] as u64) as i64, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64);
				t57[j] = if t59 { u32::MAX } else { 0 };
			}
			t52 = regs2(t57);
		} else {
			t52 = i1a17f54535bbaa2f(l, lid0, t37, t40, t51, x19);
		}
		t38 = bsl_r(t37, t52, t38);
	}
	let t60 = live & t38;
	if any(&t60) {
		let t61: R<2>;
		let t62 = bits(&t60);
		if t62.count_ones() <= 2 {
			let t63 = words2(x17);
			let mut t64 = [0u32; 8];
			let mut t65 = t62;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t63[j], 2u32);
				t64[j] = t66;
			}
			t61 = regs2(t64);
		} else {
			t61 = i31d303d93b7d97e8(l, lid0, t60, x7, x17, 2u32);
		}
		let t67: R<2> = lo(t61);
		let t68 = splat64(x7 as usize as u64) + cat_w(t67, Z2);
		let t69 = cat_w(lo(t68), hi(t68));
		let t70 = i53c6808f93654530(l, lid0, t60, t69, x21);
		let t71 = t27 * x16;
		let t72 = splat(2u32);
		let t73 = t71 + t72;
		let t74 = t27 * t73;
		let t75 = t31 + t74;
		let t76 = words2(t75);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t76[j] as usize * 1));
		let t77 = t27 * x16;
		let t78 = t77 + t7;
		let t79 = t27 * t78;
		let t80 = t31 + t79;
		let t81 = words2(t80);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t60, t82, res);
		live = live & !t60;
	}
	if any(&live) {
		let t83: R<2>;
		let t84 = bits(&live);
		if t84.count_ones() <= 2 {
			let mut t85 = [0u32; 8];
			let mut t86 = t84;
			while t86 != 0 {
				let j = t86.trailing_zeros() as usize;
				t86 &= t86 - 1;
				let t87 = i6a166fea354a0ab7(l, lid0, splat(u32::MAX), x13);
				t85[j] = if t87 { u32::MAX } else { 0 };
			}
			t83 = regs2(t85);
		} else {
			let t88 = i6a166fea354a0ab7(l, lid0, live, x13);
			t83 = splat(if t88 { u32::MAX } else { 0 });
		}
		let t89 = splat(if x13 != 5u32 { u32::MAX } else { 0 });
		let t90 = t83 & t89;
		let mut t91 = Z2;
		let t92 = live & t90;
		let t93 = live & !t90;
		if any(&t92) {
			let t94: R<2>;
			let t95 = bits(&t92);
			if t95.count_ones() <= 2 {
				let t96 = words2(x17);
				let mut t97 = [0u32; 8];
				let mut t98 = t95;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x7, t96[j]);
					t97[j] = t99;
				}
				t94 = regs2(t97);
			} else {
				t94 = i5b5f1786a106057f(l, lid0, t92, x7, x17);
			}
			let t100 = ix_on(t92, t0);
			let t101 = ld_u32(x12b.wrapping_add(8u64 as usize) as *const u8, t100, 24);
			let t102: R<2>;
			let t103 = bits(&t92);
			if t103.count_ones() <= 2 {
				let t104 = words4(x8);
				let t105 = words2(t94);
				let t106 = words2(t101);
				let t107 = words2(x18);
				let t108 = words4(x19);
				let mut t109 = [0u32; 8];
				let mut t110 = t103;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = i0e4acd4eb67f5bae(l, lid0, ((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, x7, t105[j], t106[j], t107[j], ((t108[8 + j] as u64) << 32 | t108[j] as u64) as i64);
					t109[j] = vgetq_lane_u32::<0>(t111[0]);
				}
				t102 = regs2(t109);
			} else {
				t102 = i2b96268a25a3f049(l, lid0, t92, x8, x7, t94, t101, x18, x19);
			}
			t91 = bsl_r(t92, t102, t91);
		}
		{
			let t112 = splat(4294967295u32);
			t91 = bsl_r(t93, t112, t91);
		}
		x22 = t91;
		let t113 = splat(4294967295u32);
		let t114 = cne_r(x22, t113);
		let mut t115 = Z4;
		let t116 = live & t114;
		let t117 = live & !t114;
		if any(&t116) {
			let t118 = x22 + t10;
			let t119: R<2>;
			let t120 = bits(&t116);
			if t120.count_ones() <= 2 {
				let t121 = words4(x8);
				let mut t122 = [0u32; 8];
				let mut t123 = t120;
				while t123 != 0 {
					let j = t123.trailing_zeros() as usize;
					t123 &= t123 - 1;
					let t124 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32);
					t122[j] = t124;
				}
				t119 = regs2(t122);
			} else {
				t119 = i054bbcdc25dfe1b6(l, lid0, t116, x8, 0u32);
			}
			let t125 = t119 + t7;
			let t126 = t10 * t125;
			let t127 = t118 + t126;
			let t128: R<2> = lo(t127);
			let t129 = x8 + cat_w(t128, Z2);
			let t130 = lda_u32(t129, t116);
			let t131 = cat_w(lo(t130), Z2);
			t115 = bsl_w(t116, t131, t115);
		}
		{
			let t132 = splat64(0i64 as u64);
			t115 = bsl_w(t117, t132, t115);
		}
		x23 = t115;
		let t133 = sx64(x21);
		x24 = x23 + t133;
		let t134 = lt64s(x24, splat64(0i64 as u64));
		let t135 = live & t134;
		{
			let t136 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t135, t136, res);
			live = live & !t135;
		}
		if any(&live) {
			let t137: R<2> = lo(x23);
			let t138 = t27 * x16;
			let t139 = splat(2u32);
			let t140 = t138 + t139;
			let t141 = t27 * t140;
			let t142 = t31 + t141;
			let t143 = words2(t142);
			stj_u32(live, t137, |j| (x7 as *mut u8).add(t143[j] as usize * 1));
			let t144 = cne_r(x22, t113);
			let t145 = lt64s(splat64(0i64 as u64), x23);
			let t146 = t144 & t145;
			let t147 = live & t146;
			{
				let t148: R<2> = lo(x24);
				let t149 = x22 + t10;
				let t150: R<2>;
				let t151 = bits(&t147);
				if t151.count_ones() <= 2 {
					let t152 = words4(x8);
					let mut t153 = [0u32; 8];
					let mut t154 = t151;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = i100028daf032426a(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, 0u32);
						t153[j] = t155;
					}
					t150 = regs2(t153);
				} else {
					t150 = i054bbcdc25dfe1b6(l, lid0, t147, x8, 0u32);
				}
				let t156 = t150 + t7;
				let t157 = t10 * t156;
				let t158 = t149 + t157;
				let t159: R<2> = lo(t158);
				let t160 = x8 + cat_w(t159, Z2);
				sta_u32(t160, t147, t148);
			}
			let t161 = eq64(x23, splat64(0i64 as u64));
			let t162 = lt64s(splat64(0i64 as u64), x24);
			let t163 = t161 & t162;
			let t164 = live & t163;
			{
				let t165: R<2>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = words2(x17);
					let mut t168 = [0u32; 8];
					let mut t169 = t166;
					while t169 != 0 {
						let j = t169.trailing_zeros() as usize;
						t169 &= t169 - 1;
						let t170 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t167[j], 1u32);
						t168[j] = t170;
					}
					t165 = regs2(t168);
				} else {
					t165 = i31d303d93b7d97e8(l, lid0, t164, x7, x17, 1u32);
				}
				let t171: R<2> = lo(t165);
				let t172 = splat64(x7 as usize as u64) + cat_w(t171, Z2);
				let t173 = cat_w(lo(t172), hi(t172));
				let t174 = i53c6808f93654530(l, lid0, t164, t173, t7);
				let t175: R<2>;
				let t176 = bits(&t164);
				if t176.count_ones() <= 2 {
					let t177 = words2(x17);
					let mut t178 = [0u32; 8];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t177[j], 3u32);
						t178[j] = t180;
					}
					t175 = regs2(t178);
				} else {
					t175 = i31d303d93b7d97e8(l, lid0, t164, x7, x17, 3u32);
				}
				let t181 = x16 + t7;
				let t182: R<2> = lo(t175);
				let t183 = splat64(x7 as usize as u64) + cat_w(t182, Z2);
				let t184 = cat_w(lo(t183), hi(t183));
				x25 = ie4fc8ca953bb18c1(l, lid0, t164, t184, t181);
				let t185: R<2>;
				let t186 = bits(&t164);
				if t186.count_ones() <= 2 {
					let t187 = words2(x16);
					let mut t188 = [0u32; 8];
					let mut t189 = t186;
					while t189 != 0 {
						let j = t189.trailing_zeros() as usize;
						t189 &= t189 - 1;
						let t190 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x7, t187[j]);
						t188[j] = t190;
					}
					t185 = regs2(t188);
				} else {
					t185 = i398b978bd722342d(l, lid0, t164, x7, x16);
				}
				let t191 = x18 + t7;
				let t192 = t191 + t34;
				let t193 = t10 * t192;
				let t194 = t185 + t193;
				let t195 = cat_w(lo(x25), Z2);
				let t196 = words2(t194);
				stj_u64(t164, t195, |j| (x7 as *mut u8).add(t196[j] as usize * 1));
				let t197: R<2>;
				let t198 = bits(&t164);
				if t198.count_ones() <= 2 {
					let t199 = words2(x17);
					let mut t200 = [0u32; 8];
					let mut t201 = t198;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x7, t199[j]);
						t200[j] = t202;
					}
					t197 = regs2(t200);
				} else {
					t197 = i5b5f1786a106057f(l, lid0, t164, x7, x17);
				}
				let t203 = splat(5u32);
				let t204 = x18 + t203;
				let t205 = t10 * t204;
				let t206: R<2> = lo(t197);
				let t207 = splat64(x7 as usize as u64) + cat_w(t206, Z2);
				let t208 = cat_w(lo(t207), hi(t207));
				let t209: R<2> = lo(t205);
				let t210 = t208 + cat_w(t209, Z2);
				let t211 = i53c6808f93654530(l, lid0, t164, t210, t7);
			}
			let t212 = live & !t163;
			{
				let t213 = lt64s(splat64(0i64 as u64), x23);
				let t214 = eq64(x24, splat64(0i64 as u64));
				let t215 = t213 & t214;
				let t216 = t212 & t215;
				{
					let t217: R<2>;
					let t218 = bits(&t216);
					if t218.count_ones() <= 2 {
						let t219 = words2(x17);
						let mut t220 = [0u32; 8];
						let mut t221 = t218;
						while t221 != 0 {
							let j = t221.trailing_zeros() as usize;
							t221 &= t221 - 1;
							let t222 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t219[j], 1u32);
							t220[j] = t222;
						}
						t217 = regs2(t220);
					} else {
						t217 = i31d303d93b7d97e8(l, lid0, t216, x7, x17, 1u32);
					}
					let t223: R<2> = lo(t217);
					let t224 = splat64(x7 as usize as u64) + cat_w(t223, Z2);
					let t225 = cat_w(lo(t224), hi(t224));
					let t226 = i53c6808f93654530(l, lid0, t216, t225, t113);
				}
			}
			let t227 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t227, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_rbound`.
pub(super) unsafe fn i1a9365e6d24cc4e9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x10 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z2; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x3 = i781c451ddbdf025e(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x2, t8);
	let t10 = live & t9;
	{
		let t11 = Z2;
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13 = ceq_r(x3, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 120);
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(t16);
				let t20 = words2(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t24 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = regs2(t21);
			} else {
				t17 = i9dc78484e9b0ed48(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25 = cne_r(x4, t8);
			let t26 = t14 & t25;
			if any(&t26) {
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t33 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = regs2(t30);
				} else {
					t27 = ib02e2bdb232ec22f(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<2>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = words2(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t40 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = regs2(t37);
				} else {
					t34 = i4a9041f1e6132c11(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41 = clt_r(x5, x6);
				let mut t42 = Z2;
				let t43 = t26 & t41;
				let t44 = t26 & !t41;
				{
					let t45 = x6 - x5;
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = Z2;
					t42 = bsl_r(t44, t46, t42);
				}
				res = bsl_r(t26, t42, res);
				live = live & !t26;
			}
			let t47 = t14 & live;
			if any(&t47) {
				let t48: R<2>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t53 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = regs2(t50);
				} else {
					t48 = id69bfeaa6e3fcff4(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54 = !t48;
				let t55 = t47 & t54;
				{
					let t56 = Z2;
					res = bsl_r(t55, t56, res);
					live = live & !t55;
				}
			}
		}
		let t57 = live & !t13;
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 120);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 120);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 120);
			let t64: R<2>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = words4(t61);
				let t67 = words2(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = regs2(t68);
			} else {
				t64 = i3440cf059c1b5924(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<2> = lo(t64);
			let t72 = t59 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t57);
			let t74: R<2>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = words2(x2);
				let t77 = words2(x3);
				let t78 = words2(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = regs2(t79);
			} else {
				t74 = i8f09894f348f5fe2(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 120);
			let t84: R<2>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = words4(t83);
				let t87 = words2(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t91 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = regs2(t88);
			} else {
				t84 = i24bb00784a5d78bb(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92 = cne_r(x8, t8);
			let mut t93 = Z2;
			let t94 = t57 & t92;
			let t95 = t57 & !t92;
			if any(&t94) {
				let t96 = if745eac4cc35b9ff(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = bsl_r(t94, t96, t93);
			}
			{
				let t97 = Z2;
				t93 = bsl_r(t95, t97, t93);
			}
			x9 = t93;
			let t98 = ceq_r(x7, t8);
			let t99 = t57 & t98;
			{
				res = bsl_r(t99, x9, res);
				live = live & !t99;
			}
			let t100 = t57 & live;
			if any(&t100) {
				let t101 = splat(4u32);
				let t102 = ceq_r(x3, t101);
				let t103 = t100 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 120);
					let t107: R<2>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = regs2(t111);
					} else {
						t107 = iac98e9ce7091c25a(l, lid0, t103, t106, x2, 2u32);
					}
					let t114 = ceq_r(t107, t8);
					t104 = bsl_r(t103, t114, t104);
				}
				let t115 = t100 & t104;
				{
					let t116 = Z2;
					res = bsl_r(t115, t116, res);
					live = live & !t115;
				}
				let t117 = t100 & live;
				if any(&t117) {
					let t118 = iea2271da19bdb293(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = words2(t117);
					for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i2ab97fae750b2caa(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x1, x2, x8);
					let t120 = i0080b3ccd98fece1(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t121 = t120 + x9;
					res = bsl_r(t117, t121, res);
					live = live & !t117;
				}
			}
		}
		if any(&live) {
			let t122 = ix_on(live, t0);
			let t123 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t122, 120);
			let t124: R<2>;
			let t125 = bits(&live);
			if t125.count_ones() <= 2 {
				let t126 = words4(t123);
				let t127 = words2(x2);
				let mut t128 = [0u32; 8];
				let mut t129 = t125;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], 2u32);
					t128[j] = t130;
				}
				t124 = regs2(t128);
			} else {
				t124 = iac98e9ce7091c25a(l, lid0, live, t123, x2, 2u32);
			}
			x11 = t124;
			let t131 = ix_on(live, t0);
			let t132 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t131, 120);
			let t133: R<2>;
			let t134 = bits(&live);
			if t134.count_ones() <= 2 {
				let t135 = words4(t132);
				let t136 = words2(x2);
				let mut t137 = [0u32; 8];
				let mut t138 = t134;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j], 3u32);
					t137[j] = t139;
				}
				t133 = regs2(t137);
			} else {
				t133 = iac98e9ce7091c25a(l, lid0, live, t132, x2, 3u32);
			}
			x12 = t133;
			let t140 = ix_on(live, t0);
			let t141 = ld_u64(x0b as *const u8, t140, 120);
			let t142: R<2>;
			let t143 = bits(&live);
			if t143.count_ones() <= 2 {
				let t144 = words4(t141);
				let t145 = words2(x11);
				let mut t146 = [0u32; 8];
				let mut t147 = t143;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
					t146[j] = vgetq_lane_u32::<0>(t148[0]);
				}
				t142 = regs2(t146);
			} else {
				t142 = icc4964c5f18c2c5d(l, lid0, live, t141, x11);
			}
			x13 = t142;
			let t149 = ix_on(live, t0);
			let t150 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t149, 120);
			let t151: R<2>;
			let t152 = bits(&live);
			if t152.count_ones() <= 2 {
				let t153 = words4(t150);
				let t154 = words2(x1);
				let mut t155 = [0u32; 8];
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
					t155[j] = if t157 { u32::MAX } else { 0 };
				}
				t151 = regs2(t155);
			} else {
				t151 = i263e13c2604cb973(l, lid0, live, t150, x1);
			}
			let mut t158 = Z2;
			let t159 = live & t151;
			let t160 = live & !t151;
			{
				let t161 = splat((-1i32) as u32);
				t158 = bsl_r(t159, t161, t158);
			}
			{
				let t162 = splat(1i32 as u32);
				t158 = bsl_r(t160, t162, t158);
			}
			x14 = t158;
			let t163: R<2>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let mut t165 = [0u32; 8];
				let mut t166 = t164;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
					t165[j] = vgetq_lane_u32::<0>(t167[0]);
				}
				t163 = regs2(t165);
			} else {
				t163 = ic527d3cc2ad0c658(l, lid0, live, x0b, x0i);
			}
			x15 = t163;
			let t168: R<2>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = words2(x14);
				let t171 = words2(x15);
				let mut t172 = [0u32; 8];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t175 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t174, t170[j] as i32, t171[j] != 0);
					t172[j] = if t175 { u32::MAX } else { 0 };
				}
				t168 = regs2(t172);
			} else {
				t168 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t168;
			let t176: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[r])))));
			let t177: R<2>;
			let t178 = bits(&live);
			if t178.count_ones() <= 2 {
				let t179 = words2(t176);
				let t180 = words2(x15);
				let mut t181 = [0u32; 8];
				let mut t182 = t178;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t184 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t183, t179[j] as i32, t180[j] != 0);
					t181[j] = if t184 { u32::MAX } else { 0 };
				}
				t177 = regs2(t181);
			} else {
				t177 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t176, x15);
			}
			x17 = t177;
			let t185 = ceq_r(x12, t8);
			let t186 = live & t185;
			if any(&t186) {
				let t187 = ceq_r(x11, t8);
				let t188 = !x17;
				let t189 = t187 | t188;
				let t190 = t186 & t189;
				{
					let t191 = Z2;
					res = bsl_r(t190, t191, res);
					live = live & !t190;
				}
				let t192 = t186 & live;
				if any(&t192) {
					let t193 = ix_on(t192, t0);
					let t194 = ld_u64(x0b as *const u8, t193, 120);
					let t195 = i4adc73ec7020fc0b(l, lid0, t192, t194, x11);
					let t196 = words2(t192);
					for j in 0..8 { if t196[j] != 0 { core::ptr::copy(((t195.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					let t197 = i0080b3ccd98fece1(l, lid0, t192, x18.as_mut_ptr() as *const u8, 0u32);
					res = bsl_r(t192, t197, res);
					live = live & !t192;
				}
			}
			if any(&live) {
				let mut t198 = Z2;
				let t199 = live & x16;
				let t200 = live & !x16;
				if any(&t199) {
					let t201 = ix_on(t199, t0);
					let t202 = ld_u64(x0b as *const u8, t201, 120);
					let t203: R<2>;
					let t204 = bits(&t199);
					if t204.count_ones() <= 2 {
						let t205 = words4(t202);
						let t206 = words2(x12);
						let mut t207 = [0u32; 8];
						let mut t208 = t204;
						while t208 != 0 {
							let j = t208.trailing_zeros() as usize;
							t208 &= t208 - 1;
							let t209 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
							t207[j] = vgetq_lane_u32::<0>(t209[0]);
						}
						t203 = regs2(t207);
					} else {
						t203 = icc4964c5f18c2c5d(l, lid0, t199, t202, x12);
					}
					let t210 = t203 - x13;
					t198 = bsl_r(t199, t210, t198);
				}
				{
					let t211 = Z2;
					t198 = bsl_r(t200, t211, t198);
				}
				x19 = t198;
				let t212 = ceq_r(x11, t8);
				let t213 = !x17;
				let t214 = t212 | t213;
				let t215 = live & t214;
				{
					res = bsl_r(t215, x19, res);
					live = live & !t215;
				}
				if any(&live) {
					x20 = x12;
					let mut t216 = live;
					loop {
						let t217 = cne_r(x20, t8);
						let t218 = cne_r(x20, x11);
						let t219 = t217 & t218;
						t216 = t216 & t219;
						if !any(&t216) { break; }
						let t220 = ix_on(t216, t0);
						let t221 = ld_u64(x0b as *const u8, t220, 120);
						let t222 = ief9a5e5d927dcf60(l, lid0, t216, t221, x20);
						let t223 = iota(0u32);
						let t224 = ix_on(t216, t223);
						let t225 = ld_u32((t222.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t224, 80);
						x20 = bsl_r(t216, t225, x20);
					}
					let t226 = cne_r(x20, x11);
					let t227 = live & t226;
					{
						let t228 = x19 + x13;
						res = bsl_r(t227, t228, res);
						live = live & !t227;
					}
					if any(&live) {
						x20 = x12;
						let mut t229 = live;
						loop {
							let t230 = cne_r(x20, x11);
							t229 = t229 & t230;
							if !any(&t229) { break; }
							let t231 = ix_on(t229, t0);
							let t232 = ld_u64(x0b as *const u8, t231, 120);
							let t233 = ief9a5e5d927dcf60(l, lid0, t229, t232, x20);
							let t234: R<2>;
							let t235 = bits(&t229);
							if t235.count_ones() <= 2 {
								let mut t236 = [0u32; 8];
								let mut t237 = t235;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238: *const u8 = ((t233.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t239 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t238);
									t236[j] = t239;
								}
								t234 = regs2(t236);
							} else {
								t234 = i3236d08c000a06c2(l, lid0, t229, t233.as_ptr() as *const u8, 0u32);
							}
							let t240 = x19 + t234;
							x19 = bsl_r(t229, t240, x19);
							let t241 = iota(0u32);
							let t242 = ix_on(t229, t241);
							x20 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t242, 80);
							let t243 = t229 & live;
						}
						res = bsl_r(live, x19, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wn_cap`.
pub(super) unsafe fn i1ac3501ae3eaa512(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 4u32;
	} else {
		t0 = 16u32;
	}
	res = i100028daf032426a(l, lid0, live, x0, t0);
	return res;
}

/// `po_before`.
pub(super) unsafe fn i1af20b48829a3e7f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = ceq_r(x2, t0);
	let t2 = splat(5u32);
	let t3 = ceq_r(x2, t2);
	let t4 = t1 | t3;
	let t5 = live & !t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = splat(1u32);
		let t8 = ceq_r(x2, t7);
		let t9 = t5 & t8;
		let mut t10: R<2> = t8;
		if any(&t9) {
			let t11 = ia0daabd5d1522c3f(l, lid0, t9, x0, x1b, x1i, x3, x4);
			t10 = bsl_r(t9, t11, t10);
		}
		t6 = bsl_r(t5, t10, t6);
	}
	res = t6;
	return res;
}

/// `wn_pow2`.
pub(super) unsafe fn i1b1f42977ffbce73(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = splat(16u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x1_j < x0_j) { break; }
					x1_j = x1_j.wrapping_mul(2u32);
				}
				let mut t5 = words2(x1);
				t5[j] = x1_j as u32;
				x1 = regs2(t5);
			}
			break;
		}
		let t6 = clt_r(x1, x0);
		t0 = t0 & t6;
		if !any(&t0) { break; }
		let t7 = splat(2u32);
		let t8 = x1 * t7;
		x1 = bsl_r(t0, t8, x1);
	}
	res = x1;
	return res;
}

/// `wv_xvalue`.
pub(super) unsafe fn i1b3df94aa073283f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t3 = t2 & t0;
	let t4 = splat(253u32);
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = splat(4u32);
		let t8 = t7 + x2;
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words2(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t11[j]);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(a1 as usize as u64);
			let t16 = splat(a2);
			t9 = i3440cf059c1b5924(l, lid0, t6, t15, t16, t8);
		}
		let t17 = ix_on(t6, t9);
		let t18 = ld_u32(a1 as *const u8, t17, 1);
		let t19: R<4>;
		let t20 = bits(&t6);
		if t20.count_ones() <= 2 {
			let t21 = words2(t18);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ida16f58f53057246(l, lid0, splat(u32::MAX), a0, t21[j]);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[8 + j] = (t25 >> 32) as u32;
			}
			t19 = regs4(t22);
		} else {
			let t26 = splat64(a0 as usize as u64);
			t19 = i57c85fee6628e56a(l, lid0, t6, t26, t18);
		}
		res = bsl_w(t6, t19, res);
		live = live & !t6;
	}
	if any(&live) {
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, 0u32);
				t29[j] = t31;
			}
			t27 = regs2(t29);
		} else {
			let t32 = i42df9b8a8d868343(l, lid0, live, a1, a2, 0u32);
			t27 = splat(t32);
		}
		let t33 = ix_on(live, t27);
		let t34 = ld_u32(a1 as *const u8, t33, 1);
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = words2(t34);
			let t38 = words2(x2);
			let mut t39 = [0u32; 8];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = idda477fe00a1b0cf(l, lid0, splat(u32::MAX), a3, t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = regs2(t39);
		} else {
			let t42 = splat64(a3 as usize as u64);
			t35 = ic49eb2124985899e(l, lid0, live, t42, t34, x2);
		}
		x4 = t35;
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(x4);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), a3, t45[j]);
				t46[j] = t48;
			}
			t43 = regs2(t46);
		} else {
			let t49 = splat64(a3 as usize as u64);
			t43 = id903ea0259d66032(l, lid0, live, t49, x4);
		}
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words2(t43);
			let mut t53 = [0u32; 8];
			let mut t54 = t51;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), a4, t52[j]);
				t53[j] = vgetq_lane_u32::<0>(t55[0]);
			}
			t50 = regs2(t53);
		} else {
			let t56 = splat64(a4 as usize as u64);
			t50 = i1a46d011370c78c3(l, lid0, live, t56, t43);
		}
		x5 = t50;
		let t57: R<2>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = words2(x4);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t59[j]);
				t60[j] = t62;
			}
			t57 = regs2(t60);
		} else {
			let t63 = splat64(a3 as usize as u64);
			t57 = i781c451ddbdf025e(l, lid0, live, t63, x4);
		}
		let t64 = splat(2u32);
		let t65 = ceq_r(t57, t64);
		let mut t66 = Z2;
		let t67 = live & t65;
		let t68 = live & !t65;
		if any(&t67) {
			let t69: R<2>;
			let t70 = bits(&t67);
			if t70.count_ones() <= 2 {
				let t71 = words2(x5);
				let mut t72 = [0u32; 8];
				let mut t73 = t70;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t71[j]);
					t72[j] = t74;
				}
				t69 = regs2(t72);
			} else {
				let t75 = splat64(a4 as usize as u64);
				t69 = ic7bc473933786b7b(l, lid0, t67, t75, x0.wrapping_add(40usize), x5);
			}
			t66 = bsl_r(t67, t69, t66);
		}
		{
			let t76 = splat(4294967295u32);
			t66 = bsl_r(t68, t76, t66);
		}
		x6 = t66;
		let t77 = splat(4294967295u32);
		let t78 = cne_r(x6, t77);
		let t79 = live & t78;
		if any(&t79) {
			let t80: R<4>;
			let t81 = bits(&t79);
			if t81.count_ones() <= 2 {
				let t82 = words2(x6);
				let mut t83 = [0u32; 16];
				let mut t84 = t81;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t82[j]);
					let t86: u64 = t85 as usize as u64;
					t83[j] = t86 as u32;
					t83[8 + j] = (t86 >> 32) as u32;
				}
				t80 = regs4(t83);
			} else {
				let t87 = splat64(a5 as usize as u64);
				t80 = iff24b5ab0e9fa887(l, lid0, t79, t87, x0.wrapping_add(40usize), x6);
			}
			let t88 = splat(4u32);
			let t89 = t88 + x2;
			let t90: R<2>;
			let t91 = bits(&t79);
			if t91.count_ones() <= 2 {
				let t92 = words2(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t92[j]);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				let t96 = splat64(a1 as usize as u64);
				let t97 = splat(a2);
				t90 = i3440cf059c1b5924(l, lid0, t79, t96, t97, t89);
			}
			let t98 = ix_on(t79, t90);
			let t99 = ld_u32(a1 as *const u8, t98, 1);
			let t100: R<4>;
			let t101 = bits(&t79);
			if t101.count_ones() <= 2 {
				let t102 = words4(t80);
				let t103 = words2(t99);
				let t104 = words2(x3);
				let mut t105 = [0u32; 16];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[8 + j] = (t108 >> 32) as u32;
				}
				t100 = regs4(t105);
			} else {
				t100 = i1c5ec8f209decd30(l, lid0, t79, t80, t99, x3);
			}
			res = bsl_w(t79, t100, res);
			live = live & !t79;
		}
		if any(&live) {
			let t109: R<2>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, 2u32);
					t111[j] = t113;
				}
				t109 = regs2(t111);
			} else {
				let t114 = i42df9b8a8d868343(l, lid0, live, a1, a2, 2u32);
				t109 = splat(t114);
			}
			let t115 = ix_on(live, t109);
			x7 = ld_u32(a1 as *const u8, t115, 1);
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = words2(x4);
				let mut t119 = [0u32; 8];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t118[j]);
					t119[j] = t121;
				}
				t116 = regs2(t119);
			} else {
				let t122 = splat64(a3 as usize as u64);
				t116 = i781c451ddbdf025e(l, lid0, live, t122, x4);
			}
			let t123 = ceq_r(t116, t64);
			let t124 = live & t123;
			let mut t125: R<2> = t123;
			if any(&t124) {
				let t126: R<2>;
				let t127 = bits(&t124);
				if t127.count_ones() <= 2 {
					let t128 = words2(x4);
					let mut t129 = [0u32; 8];
					let mut t130 = t127;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), a3, t128[j]);
						t129[j] = if t131 { u32::MAX } else { 0 };
					}
					t126 = regs2(t129);
				} else {
					let t132 = splat64(a3 as usize as u64);
					t126 = i263e13c2604cb973(l, lid0, t124, t132, x4);
				}
				t125 = bsl_r(t124, t126, t125);
			}
			let t133 = live & t125;
			{
				let t134: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
				x7 = bsl_r(t133, t134, x7);
			}
			let t135 = splat(4u32);
			let t136 = t135 + x2;
			let t137: R<2>;
			let t138 = bits(&live);
			if t138.count_ones() <= 2 {
				let t139 = words2(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t139[j]);
					t140[j] = t142;
				}
				t137 = regs2(t140);
			} else {
				let t143 = splat64(a1 as usize as u64);
				let t144 = splat(a2);
				t137 = i3440cf059c1b5924(l, lid0, live, t143, t144, t136);
			}
			let t145 = ix_on(live, t137);
			x8 = ld_u32(a1 as *const u8, t145, 1);
			let t146: R<2>;
			let t147 = bits(&live);
			if t147.count_ones() <= 2 {
				let t148 = words2(x5);
				let mut t149 = [0u32; 8];
				let mut t150 = t147;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i71722801c4105559(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t148[j]);
					t149[j] = t151;
				}
				t146 = regs2(t149);
			} else {
				let t152 = splat64(a4 as usize as u64);
				t146 = ia557c74d307fb81d(l, lid0, live, t152, x0.wrapping_add(40usize), x5);
			}
			x9 = t146;
			let t153 = splat(2147483648u32);
			let t154 = x8 & t153;
			let t155 = Z2;
			let t156 = cne_r(t154, t155);
			let t157 = cne_r(x9, t77);
			let t158 = t156 & t157;
			let t159 = live & t158;
			if any(&t159) {
				let t160: R<4>;
				let t161 = bits(&t159);
				if t161.count_ones() <= 2 {
					let t162 = words2(x9);
					let t163 = words2(x8);
					let t164 = words2(x3);
					let mut t165 = [0u32; 16];
					let mut t166 = t161;
					while t166 != 0 {
						let j = t166.trailing_zeros() as usize;
						t166 &= t166 - 1;
						let t167 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t162[j], t163[j], t164[j]);
						let t168: u64 = t167 as u64;
						t165[j] = t168 as u32;
						t165[8 + j] = (t168 >> 32) as u32;
					}
					t160 = regs4(t165);
				} else {
					let t169 = splat64(a5 as usize as u64);
					t160 = i831563435a69735f(l, lid0, t159, t169, x0.wrapping_add(40usize), x9, x8, x3);
				}
				res = bsl_w(t159, t160, res);
				live = live & !t159;
			}
			if any(&live) {
				let t170 = splat(12u32);
				let t171 = x4 + t170;
				let t172 = ix_on(live, t171);
				let t173 = ld_u32(a3 as *const u8, t172, 1);
				let t174 = splat(536870912u32);
				let t175 = t173 & t174;
				let t176 = cne_r(t175, t155);
				let t177 = splat(1073741824u32);
				let t178 = x8 & t177;
				let t179 = cne_r(t178, t155);
				let t180 = t176 & t179;
				let t181 = live & t180;
				if any(&t181) {
					let t182: R<2>;
					let t183 = bits(&t181);
					if t183.count_ones() <= 2 {
						let t184 = words2(x4);
						let mut t185 = [0u32; 8];
						let mut t186 = t183;
						while t186 != 0 {
							let j = t186.trailing_zeros() as usize;
							t186 &= t186 - 1;
							let t187 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), a3, t184[j]);
							t185[j] = t187;
						}
						t182 = regs2(t185);
					} else {
						let t188 = splat64(a3 as usize as u64);
						t182 = icbe997ebadc373c4(l, lid0, t181, t188, x4);
					}
					let t189 = splat(1u32);
					let t190 = t182 - t189;
					let t191 = ceq_r(x3, t190);
					let t192 = splat(2147483647u32);
					let t193 = ceq_r(x8, t192);
					let t194 = t191 | t193;
					let t195 = t181 & t194;
					{
						let t196 = splat64(0i64 as u64);
						res = bsl_w(t195, t196, res);
						live = live & !t195;
					}
					let t197 = t181 & live;
					if any(&t197) {
						let t198: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
						x7 = bsl_r(t197, t198, x7);
						let t199 = splat(1073741823u32);
						let t200 = x8 & t199;
						x8 = bsl_r(t197, t200, x8);
					}
				}
				if any(&live) {
					let t201: R<2>;
					let t202 = bits(&live);
					if t202.count_ones() <= 2 {
						let t203 = words2(x4);
						let mut t204 = [0u32; 8];
						let mut t205 = t202;
						while t205 != 0 {
							let j = t205.trailing_zeros() as usize;
							t205 &= t205 - 1;
							let t206 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t203[j]);
							t204[j] = t206;
						}
						t201 = regs2(t204);
					} else {
						let t207 = splat64(a3 as usize as u64);
						t201 = i781c451ddbdf025e(l, lid0, live, t207, x4);
					}
					let t208: R<2>;
					let t209 = bits(&live);
					if t209.count_ones() <= 2 {
						let t210 = words2(x5);
						let t211 = words2(t201);
						let t212 = words2(x7);
						let mut t213 = [0u32; 8];
						let mut t214 = t209;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), x0, t210[j], t211[j], t212[j] as i32);
							t213[j] = t215;
						}
						t208 = regs2(t213);
					} else {
						t208 = ic7f10d891c873f9f(l, lid0, live, x0, x5, t201, x7);
					}
					x10 = t208;
					let t216 = splat64(a5 as usize as u64);
					let t217 = splat64(a4 as usize as u64);
					let t218 = i228417d9acec3e21(l, lid0, live, t216, t217, x5, x10, x8, x3);
					res = bsl_w(live, t218, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn i1b5bdfd2a5dea401(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id0a9b459a338ba53(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id0a9b459a338ba53(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_clear`.
#[inline]
pub(super) unsafe fn i1b62d6e41644d4df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `fr_stride`.
#[inline]
pub(super) unsafe fn i1b770397930c0f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i1b7e3059078c7ced(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `ch_fn_entries`.
pub(super) unsafe fn i1c0c2feb7c8be98a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i23810e1cd5166f70(l, lid0, live, x0, x1, 1u32);
	x2 = t0.wrapping_shr(8u32 as u32) & 255u32;
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		x4 = i23810e1cd5166f70(l, lid0, live, x0, x1, 1u32.wrapping_add(x3));
		let mut t1: bool = x4 != 0u32;
		if t1 {
			t1 = (x4.wrapping_shr(16u32 as u32) & 15u32) > x2;
		}
		if t1 {
			x2 = x4.wrapping_shr(16u32 as u32) & 15u32;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `ch_pv_of`.
#[inline(never)]
pub(super) unsafe fn i1c292bc388c3845a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>, x4: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x11, mut x12, mut x14] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat(24u32);
		let t6 = t5 * x2;
		let t7 = splat(2560u32);
		x5 = t7 + t6;
		let t8 = splat64(a0 as usize as u64);
		let t9 = splat(a1);
		let t10 = Z2;
		let t11 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t10);
		sta_u64(x4, live, t11);
		let t12 = splat(1u32);
		let t13 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t12);
		let t14 = x4 + splat64(8u64);
		sta_u64(t14, live, t13);
		let t15 = splat(2u32);
		let t16 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t15);
		let t17 = x4 + splat64(16u64);
		sta_u64(t17, live, t16);
		let t18 = x4 + splat64(24u64);
		sta_u32(t18, live, x2);
		let t19 = splat(16u32);
		let t20 = x5 + t19;
		let t21 = ix_on(live, t20);
		let t22 = ld_u32(x1 as *const u8, t21, 1);
		let t23 = x4 + splat64(40u64);
		sta_u32(t23, live, t22);
		let t24 = splat(20u32);
		let t25 = x5 + t24;
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(x1 as *const u8, t26, 1);
		let t28 = splat(176u32);
		let t29 = t28 * t27;
		let t30 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		let t31 = t30 + t29;
		let t32 = x4 + splat64(36u64);
		sta_u32(t32, live, t31);
		let t33 = x4 + splat64(28u64);
		sta_u32(t33, live, t10);
		let t34 = x4 + splat64(32u64);
		sta_u32(t34, live, t10);
		let t35 = splat(4u32);
		let t36 = x5 + t35;
		let t37 = ix_on(live, t36);
		x6 = ld_u32(x1 as *const u8, t37, 1);
		x7 = t10;
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = x4 + splat64(40u64);
			let t40 = lda_u32(t39, t38);
			let t41 = splat(x8);
			let t42 = clt_r(t41, t40);
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43 = x4 + splat64(36u64);
			let t44 = lda_u32(t43, t38);
			let t45 = splat(176u32.wrapping_mul(x8));
			let t46 = t44 + t45;
			let t47: R<2>;
			let t48 = bits(&t38);
			if t48.count_ones() <= 2 {
				let t49 = words2(t46);
				let mut t50 = [0u32; 8];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t49[j], 32u32);
					t50[j] = t52;
				}
				t47 = regs2(t50);
			} else {
				let t53 = splat64(x1 as usize as u64);
				t47 = i1d6107b802806e0e(l, lid0, t38, t53, t46, 32u32);
			}
			let t54 = x4 + splat64(36u64);
			let t55 = lda_u32(t54, t38);
			let t56 = splat(176u32.wrapping_mul(x8));
			let t57 = t55 + t56;
			let t58: R<2>;
			let t59 = bits(&t38);
			if t59.count_ones() <= 2 {
				let t60 = words2(t57);
				let mut t61 = [0u32; 8];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t60[j], 36u32);
					t61[j] = t63;
				}
				t58 = regs2(t61);
			} else {
				let t64 = splat64(x1 as usize as u64);
				t58 = i1d6107b802806e0e(l, lid0, t38, t64, t57, 36u32);
			}
			let t65 = t47 + t58;
			let t66 = x7 + t65;
			x7 = bsl_r(t38, t66, x7);
			let t67 = t38 & live;
			let t68 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t69 = x6 - x7;
		let t70 = cge_r(x3, t69);
		let t71 = live & t70;
		if any(&t71) {
			let t72 = x6 - x7;
			let t73 = x3 - t72;
			x3 = bsl_r(t71, t73, x3);
			x9 = 0u32;
			let mut t74 = t71;
			let mut t75 = Z2;
			loop {
				let t76 = x4 + splat64(40u64);
				let t77 = lda_u32(t76, t74);
				let t78 = splat(x9);
				let t79 = clt_r(t78, t77);
				t74 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t74[r], t75[r]), t79[r])));
				if !any(&t74) { break; }
				let t80 = x4 + splat64(36u64);
				let t81 = lda_u32(t80, t74);
				let t82 = splat(176u32.wrapping_mul(x9));
				x10 = t81 + t82;
				let t83: R<2>;
				let t84 = bits(&t74);
				if t84.count_ones() <= 2 {
					let t85 = words2(x10);
					let mut t86 = [0u32; 8];
					let mut t87 = t84;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t85[j], 32u32);
						t86[j] = t88;
					}
					t83 = regs2(t86);
				} else {
					let t89 = splat64(x1 as usize as u64);
					t83 = i1d6107b802806e0e(l, lid0, t74, t89, x10, 32u32);
				}
				x11 = t83;
				let t90: R<2>;
				let t91 = bits(&t74);
				if t91.count_ones() <= 2 {
					let t92 = words2(x10);
					let mut t93 = [0u32; 8];
					let mut t94 = t91;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t92[j], 36u32);
						t93[j] = t95;
					}
					t90 = regs2(t93);
				} else {
					let t96 = splat64(x1 as usize as u64);
					t90 = i1d6107b802806e0e(l, lid0, t74, t96, x10, 36u32);
				}
				x12 = t90;
				let t97 = clt_r(x3, x11);
				let t98 = t74 & t97;
				if any(&t98) {
					let t99 = x4 + splat64(28u64);
					sta_u32(t99, t98, t12);
					let t100 = x4 + splat64(32u64);
					sta_u32(t100, t98, x10);
					t75 = t75 | t98;
				}
				let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				if any(&t101) {
					let t102 = x11 + x12;
					let t103 = clt_r(x3, t102);
					let t104 = t101 & t103;
					if any(&t104) {
						let t105 = x4 + splat64(28u64);
						sta_u32(t105, t104, t15);
						let t106 = x4 + splat64(32u64);
						sta_u32(t106, t104, x10);
						let t107 = x3 - x11;
						x3 = bsl_r(t104, t107, x3);
						t75 = t75 | t104;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t101[r], live[r]), t75[r])));
					if any(&t108) {
						let t109 = x11 + x12;
						let t110 = x3 - t109;
						x3 = bsl_r(t108, t110, x3);
					}
				}
				let t111: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				let t112 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
		let t113 = x4 + splat64(44u64);
		sta_u32(t113, live, x3);
		let t114 = x4 + splat64(28u64);
		let t115 = lda_u32(t114, live);
		let t116 = ceq_r(t115, t15);
		let t117 = live & t116;
		let mut t118: R<2> = t116;
		if any(&t117) {
			let t119 = x4 + splat64(32u64);
			let t120 = lda_u32(t119, t117);
			let t121: R<2>;
			let t122 = bits(&t117);
			if t122.count_ones() <= 2 {
				let t123 = words2(t120);
				let mut t124 = [0u32; 8];
				let mut t125 = t122;
				while t125 != 0 {
					let j = t125.trailing_zeros() as usize;
					t125 &= t125 - 1;
					let t126 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t123[j], 20u32);
					t124[j] = t126;
				}
				t121 = regs2(t124);
			} else {
				let t127 = splat64(x1 as usize as u64);
				t121 = i1d6107b802806e0e(l, lid0, t117, t127, t120, 20u32);
			}
			let t128 = cne_r(t121, t10);
			t118 = bsl_r(t117, t128, t118);
		}
		let mut t129 = Z2;
		let t130 = live & t118;
		let t131 = live & !t118;
		{
			t129 = bsl_r(t130, t12, t129);
		}
		{
			t129 = bsl_r(t131, t10, t129);
		}
		let t132 = x4 + splat64(48u64);
		sta_u32(t132, live, t129);
		let t133 = addrs_w(x4, live);
		let t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
		let t135 = x4 + splat64(8u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(8u64 as u64 as usize));
		let t137 = ldj_u64(|j| (t136[j] as *const u8) as *const u8);
		let t138 = ic2501c0538e846b5(l, lid0, live, x0, t134, t137);
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { core::ptr::copy(((t138.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x14 = i57f635dfcafdb72d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
		let mut t140 = live;
		loop {
			let t141 = cne_r(x14, t1);
			t140 = t140 & t141;
			if !any(&t140) { break; }
			let t142 = x4 + splat64(28u64);
			let t143: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(28u64 as u64 as usize));
			let t144 = ldj_u32(|j| (t143[j] as *const u8) as *const u8);
			let t145 = x4 + splat64(32u64);
			let t146: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(32u64 as u64 as usize));
			let t147 = ldj_u32(|j| (t146[j] as *const u8) as *const u8);
			let t148 = splat64(x1 as usize as u64);
			let t149 = icf626096bdf400eb(l, lid0, t140, x0, t148, t144, t147, x14);
			let t150 = x4 + splat64(48u64);
			let t151: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
			let t152 = ldj_u32(|j| (t151[j] as *const u8) as *const u8);
			let t153 = splat(64u32);
			let t154 = clt_r(t152, t153);
			let t155 = t149 & t154;
			let t156 = t140 & t155;
			{
				let t157 = x4 + splat64(48u64);
				let t158: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
				let t159 = ldj_u32(|j| (t158[j] as *const u8) as *const u8);
				let t160 = t159;
				let t161 = t159 + t12;
				sta_u32(t157, t156, t161);
			}
			let t162 = t140 & live;
			x14 = i57f635dfcafdb72d(l, lid0, t162, x13.as_mut_ptr() as *const u8, 0u32);
		}
		let t163 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t163, res);
		live = live & !live;
	}
	res
}

/// `choice_const`.
pub(super) unsafe fn i1c37e5db077bc1a4(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `span_at`.
pub(super) unsafe fn i1c43e472eaa43ec5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo(x1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<2> = lo(t1);
	let t8 = cat_w(t7, Z2) + t6;
	res = lo(t8);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i1c5ec8f209decd30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z4;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<2> = lo(t16);
		let t18 = x3 + cat_w(t17, Z2);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<2> = lo(t22);
		let t24 = x3 + cat_w(t23, Z2);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `wave_head_scan_items_inner`.
pub(super) unsafe fn i1c8a57e1aad2d779(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i001e3c11e64b38db(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i001e3c11e64b38db(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_parent`.
pub(super) unsafe fn i1c8cc5d5b29e0c7f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i39a1122d2c39b2db(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x3);
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words4(x1);
			let t8 = words2(t3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ica222af4a3011d51(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[2]);
			}
			t4 = regs4(t9);
		} else {
			t4 = i39a1122d2c39b2db(l, lid0, t0, x0, x1, t3);
		}
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i1c912951302053e6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let t9 = i73e42819266dde6d(l, lid0, t6, arg0, x3);
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = regs2(t12);
			} else {
				let t15 = i81b359a77dc94dac(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16 = clt_r(x2, x5);
			let t17 = t6 & t16;
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = i089ce51093cd66fe(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20 = clt_r(x6, t19);
				let mut t21 = Z2;
				let t22 = t17 & t20;
				let t23 = t17 & !t20;
				{
					t21 = bsl_r(t22, x6, t21);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = bsl_r(t23, t24, t21);
				}
				res = bsl_r(t17, t21, res);
				live = live & !t17;
			}
			let t25 = t6 & live;
			if any(&t25) {
				x2 = x2 - x5;
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

