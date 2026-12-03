//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `packed_get`.
pub(super) unsafe fn i65892bd76409583f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<4>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = words4(x3);
			let t10 = words2(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i60f50eb3de826f5d(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			t7 = i3bde4c6953c78b3b(l, lid0, t6, x3, x1);
		}
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i709023ec907c37f3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				let t21: u64 = t20 as usize as u64;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t15 = regs4(t18);
		} else {
			t15 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
		}
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words4(t15);
			let t25 = words2(x1);
			let mut t26 = [0u32; 16];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i60f50eb3de826f5d(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t22 = regs4(t26);
		} else {
			t22 = i3bde4c6953c78b3b(l, lid0, live, t15, x1);
		}
		x4 = t22;
		let t30 = x3 + splat64(8u64);
		let t31: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
		let t32: R<4>;
		let t33 = bits(&live);
		if t33.count_ones() <= 2 {
			let t34 = words4(t30);
			let t35 = words2(x1);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as u64 as usize as *const u8, t35[j]);
				let t39: u64 = t38 as u64;
				t36[j] = t39 as u32;
				t36[8 + j] = (t39 >> 32) as u32;
			}
			t32 = regs4(t36);
		} else {
			t32 = i9429ea1a8ac414d9(l, lid0, live, t30, x1);
		}
		x5 = t32;
		let t40 = x3 + splat64(0u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
		x6 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t42 = ceq_r(x6, t4);
		let t43 = live & t42;
		{
			let t44 = x5 + x4;
			res = bsl_w(t43, t44, res);
			live = live & !t43;
		}
		if any(&live) {
			let t45 = x3 + splat64(72u64);
			let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
			let t47: R<4>;
			let t48 = bits(&live);
			if t48.count_ones() <= 2 {
				let t49 = words4(t45);
				let t50 = words2(x1);
				let mut t51 = [0u32; 16];
				let mut t52 = t48;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as u64 as usize as *const u8, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t47 = regs4(t51);
			} else {
				t47 = i9429ea1a8ac414d9(l, lid0, live, t45, x1);
			}
			let t55: R<2> = lo(x6);
			let t56 = shlv64(splat64(1i64 as u64), t55);
			let t57 = t56 - splat64(1i64 as u64);
			let t58 = x4 & t57;
			x7 = t47 + t58;
			let t59: R<2> = lo(x6);
			let t60 = sarv64(x4, t59);
			let t61 = x5 + t60;
			let t62: R<2> = lo(x6);
			let t63 = shlv64(t61, t62);
			let t64 = t63 | x7;
			res = bsl_w(live, t64, res);
			live = live & !live;
		}
	}
	res
}

/// `member_kills_n`.
pub(super) unsafe fn i65a23afd6e0d9404(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i3dc9be76120e6eac(l, lid0, live, a3);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `k0_pass_clear_items_inner`.
pub(super) unsafe fn i65b0fc808d23543b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i92c6c7fa06b7e6b5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i92c6c7fa06b7e6b5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `ic_line`.
#[inline]
pub(super) unsafe fn i65def697ce86e620(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64) -> i64 {
	let mut x2: u64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x2 = (x0 as u64).wrapping_mul((x1 as u32) as u64);
	x3 = (x0 as i64).wrapping_mul(x1.wrapping_shr(32i64 as u32));
	res = (x3 as u64).wrapping_shl(16u64 as u32).wrapping_add(x2.wrapping_shr(16u64 as u32)) as i64;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i6631d58fdfe163c6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = t6 & live;
	if any(&t7) {
		let t8 = splat(1u32);
		x3 = x2 + t8;
		x4 = x3;
		loop {
			let t9 = clt_r(x4, t0);
			let t10 = ix_on(live, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13 = cne_r(t11, t12);
			let t14 = t9 & t13;
			let t15 = t14 & live;
			if !any(&t15) { break; }
			let t16 = x4 + t8;
			let t17 = x4;
			x4 = t16;
		}
		let t18 = clt_r(x4, t0);
		let mut t19 = Z2;
		let t20 = live & t18;
		let t21 = live & !t18;
		{
			let t22 = x4 + t8;
			t19 = bsl_r(t20, t22, t19);
		}
		{
			t19 = bsl_r(t21, x4, t19);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t23 = splat64(a1 as usize as u64);
		let t24 = if0fc9f7f949af8b7(l, lid0, live, t23, x2, t0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26 = ceq_r(x4, t25);
		let t27 = t26 & live;
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = splat64(a1 as usize as u64);
	x6 = i529bc149396b3b04(l, lid0, live, t28, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(x6, t29);
	let t31 = t30 & live;
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33 = cge_r(x6, t32);
	let t34 = splat(56320u32);
	let t35 = clt_r(x6, t34);
	let t36 = t33 & t35;
	let t37 = splat(1u32);
	let t38 = x5 + t37;
	let t39 = clt_r(t38, t0);
	let t40 = t36 & t39;
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(92i32 as u32);
	let t44 = ceq_r(t42, t43);
	let t45 = t40 & t44;
	let t46 = x5 + t37;
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(117i32 as u32);
	let t50 = ceq_r(t48, t49);
	let t51 = t45 & t50;
	let t52 = t51 & live;
	if any(&t52) {
		let t53 = splat(2u32);
		let t54 = x5 + t53;
		x7 = if0fc9f7f949af8b7(l, lid0, live, t28, t54, t0, 4u32);
		let t55 = ceq_r(x7, t29);
		let mut t56 = Z2;
		let t57 = live & t55;
		let t58 = live & !t55;
		{
			t56 = bsl_r(t57, t29, t56);
		}
		if any(&t58) {
			let t59 = x5 + t53;
			let t60: R<2>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = words2(t59);
				let t63 = words2(x7);
				let mut t64 = [0u32; 8];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t62[j], t63[j]);
					t64[j] = t66;
				}
				t60 = regs2(t64);
			} else {
				t60 = i529bc149396b3b04(l, lid0, t58, t28, t59, x7);
			}
			t56 = bsl_r(t58, t60, t56);
		}
		x8 = t56;
		let t67 = cge_r(x8, t34);
		let t68 = splat(57344u32);
		let t69 = clt_r(x8, t68);
		let t70 = t67 & t69;
		let t71 = t70 & live;
		if any(&t71) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t72 = x6 - t32;
			let t73: R<2> = R(core::array::from_fn(|r| vshlq_u32(t72[r], vdupq_n_s32((10u32 & 31) as i32))));
			let t74 = splat(65536u32);
			let t75 = t74 + t73;
			let t76 = x8 - t34;
			res = t75 + t76;
			return res;
		}
	}
	let t77 = i39de85c81bc55f60(l, lid0, live, x6);
	let mut t78 = Z2;
	let t79 = live & t77;
	let t80 = live & !t77;
	{
		t78 = bsl_r(t79, x6, t78);
	}
	{
		t78 = bsl_r(t80, t29, t78);
	}
	res = t78;
	return res;
}

/// `phase_pscan`.
pub(super) unsafe fn i663df06b49119414(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, shared: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x6 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x10 = t4;
		let t13 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x10, x2, x3, shared);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15 = cne_r(x10, t0);
			{
				let t16 = x7 + x11_0;
				let t17 = splat(4u32);
				let t18 = t17 * t16;
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20 = t19 + t18;
				let t21 = words2(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22 = x7 + x11_0;
			let t23 = t22 + x10;
			let t24 = splat(1u32);
			let t25 = t23 - t24;
			let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t27 = words2(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29 = clt_r(t1, t28);
			let t30 = live & t29;
			{
				let t31 = cne_r(x10, t0);
				let t32 = t30 & t31;
				{
					let t33 = x7 + x11_0;
					let t34 = splat(4u32);
					let t35 = t34 * t33;
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37 = t36 + t35;
					let t38 = words2(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39 = x7 + x11_0;
				let t40 = t39 + x10;
				let t41 = splat(1u32);
				let t42 = t40 - t41;
				let t43: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t44 = words2(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46 = cne_r(t45, t0);
		let t47 = live & t46;
		{
			live = live & !t47;
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49 = t48 * x7;
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51 = t50 + t49;
			let t52 = splat(x6);
			let t53 = words2(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
			let t55: R<2>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i9d514009506246fc(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = regs2(t57);
			let t60 = ib78f927566146bf8(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i669e6dd3775b6495(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i720f0686bd30d46f(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i66a6b6c7883679aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2762079058c7e075(l, lid0, live, x0, x1, x2, 2u32, x3);
	res = lo(t0);
	return res;
}

/// `own_print`.
pub(super) unsafe fn i66e3a9bffdf839aa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i03ec347f477c009f(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn i672d8109849a27bb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = ic7aab19cdb1ec431(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z2;
	let t9 = cgt_r(t7, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t15 = x3 + t14;
		let t16: R<2> = lo(t15);
		let t17 = t13 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = t20 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t10);
		let t26 = i8390d68c08d6c3d7(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28 = ceq_r(t26, t27);
		t11 = bsl_r(t10, t28, t11);
	}
	let t29 = live & t11;
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = live & !t29;
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(204u64 as usize) as *const u8, t42, 208);
			let t44 = iota(x5);
			let t45 = clt_r(t44, t43);
			let t46 = t40 & t45;
			let mut t47: R<2> = t45;
			if any(&t46) {
				let t48 = ceq_r(t44, t7);
				let t49 = t46 & !t48;
				let mut t50: R<2> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t54 = x3 + t53;
					let t55: R<2> = lo(t54);
					let t56 = t52 + cat_w(t55, Z2);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t61 = x3 + t60;
					let t62: R<2> = lo(t61);
					let t63 = t59 + cat_w(t62, Z2);
					let t64 = lda_u32(t63, t49);
					let t65 = i8390d68c08d6c3d7(l, lid0, t49, x0b, x0i, t57, t64);
					let t66 = ceq_r(t65, t39);
					t50 = bsl_r(t49, t66, t50);
				}
				t47 = bsl_r(t46, t50, t47);
			}
			t40 = t40 & t47;
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t70 = x3 + t69;
			let t71: R<2> = lo(t70);
			let t72 = t68 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t40);
			let t74: R<2>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = words2(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = i474c8a11cdb3328b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = regs2(t77);
			} else {
				t74 = ibad5efcb018469f7(l, lid0, t40, x0b, x0i, t73);
			}
			let t80 = x4 + t74;
			x4 = bsl_r(t40, t80, x4);
			let t81 = t40 & live;
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t82[r]))));
		let t84 = splat(1i32 as u32);
		let t85: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
		let t86 = t83 | t85;
		let t87 = live & t86;
		if any(&t87) {
			i21090831b5e422bc(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t88[r]))));
		let mut t90 = Z2;
		let t91 = live & t89;
		let t92 = live & !t89;
		{
			let t93 = splat((-1i32) as u32);
			t90 = bsl_r(t91, t93, t90);
		}
		{
			let t94: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
			let mut t95 = Z2;
			let t96 = t92 & t94;
			let t97 = t92 & !t94;
			{
				t95 = bsl_r(t96, t84, t95);
			}
			{
				t95 = bsl_r(t97, x4, t95);
			}
			t90 = bsl_r(t92, t95, t90);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t103 = t101 + t102;
		let t104: R<2> = lo(t103);
		let t105 = t99 + cat_w(t104, Z2);
		sta_u32(t105, live, t90);
	}
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i675481f2228d086e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x47: [R<2>; 3] = [Z2; 3];
	let mut x48: [R<2>; 3] = [Z2; 3];
	let mut x49: [R<2>; 3] = [Z2; 3];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x53: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: u32 = 0;
	let mut x37_12: u32 = 0;
	let mut x37_16: u32 = 0;
	let mut x37_20: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x54, mut x52_0, mut x52_4] = [Z2; 6];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x37_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x37_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x37_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x38 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = x37_0 as u32;
	let t16 = Z2;
	x41 = t16;
	x42 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x38);
	x43 = 4294967295u32;
	x44 = 0u32;
	x45 = 0u32;
	loop {
		if !(x45 < x42) { break; }
		x46 = x30.wrapping_add(x45);
		let t17 = iota(x46);
		let t18 = splat(x42);
		let t19 = clt_r(t17, t18);
		let mut t20: R<2> = t19;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 8];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32));
					t23[j] = t25 as u32;
				}
				t21 = regs2(t23);
			} else {
				let t26 = splat64(x38 as usize as u64);
				t21 = i3a9a1e2bf6fa96be(l, lid0, t19, t26, t17);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t21[r]), vreinterpretq_s32_u32(t27[r]))));
			t20 = bsl_r(t19, t28, t20);
		}
		x50 = t20;
		x51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x50) {
			let t29 = t0.as_ptr();
			let t30 = i087eed09742d1729(l, lid0, x50, t29, x40, x38, t17, x37_12, &mut x47);
			x51 = bsl_r(x50, t30, x51);
			let t31 = t0.as_ptr();
			let t32 = i087eed09742d1729(l, lid0, x50, t31, x40, x38, t17, x37_16, &mut x48);
			let t33 = t32 & x51;
			x51 = bsl_r(x50, t33, x51);
			let t34 = t0.as_ptr();
			let t35 = i087eed09742d1729(l, lid0, x50, t34, x40, x38, t17, x37_20, &mut x49);
			let t36 = t35 & x51;
			x51 = bsl_r(x50, t36, x51);
		}
		let mut t37 = Z2;
		let t38 = !x51;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(x51, t39, t37);
		}
		{
			t37 = bsl_r(t38, t16, t37);
		}
		let t40 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t37, x30, x31, shared);
		let t41 = iota(0u32);
		x52_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x52_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42 = !x51;
		let t43 = x50 & t42;
		let mut t44 = Z2;
		let t45 = !t43;
		{
			t44 = bsl_r(t43, t17, t44);
		}
		{
			let t46 = splat(4294967295u32);
			t44 = bsl_r(t45, t46, t44);
		}
		x53 = i022f67c35f6e9be6(l, lid0, splat(u32::MAX), t44, x30, x31, shared);
		let t47: u32;
		if ((x53) < (x43)) {
			t47 = x53;
		} else {
			t47 = x43;
		}
		x43 = t47;
		let mut t48 = Z2;
		let t49 = !x51;
		{
			let t50: R<2> = R(core::array::from_fn(|r| vshlq_u32(x49[2][r], vdupq_n_s32(-3))));
			t48 = bsl_r(x51, t50, t48);
		}
		{
			t48 = bsl_r(t49, t16, t48);
		}
		let t51 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), t48, x30, x31, shared);
		x44 = x44.wrapping_add(t51);
		{
			x54 = x41 + x52_0;
			let t52: R<4>;
			let t53 = bits(&x51);
			if t53.count_ones() <= 2 {
				let mut t54 = [0u32; 16];
				let mut t55 = t53;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32), x37_8);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t52 = regs4(t54);
			} else {
				let t58 = splat64(x38 as usize as u64);
				let t59 = splat(x37_8);
				t52 = i1c5ec8f209decd30(l, lid0, x51, t58, t17, t59);
			}
			let t60 = splat(8u32);
			let t61 = t60 * x54;
			let t62 = t61 + t16;
			let t63 = t60 * t62;
			let t64 = splat(352u32);
			let t65 = t64 + t63;
			let t66 = words2(t65);
			stj_u64(x51, t52, |j| (x39 as *mut u8).add(t66[j] as usize * 1));
			let t67 = t60 * x54;
			let t68 = splat(1u32);
			let t69 = t67 + t68;
			let t70 = t60 * t69;
			let t71 = t64 + t70;
			let t72: R<2> = lo(x47[0]);
			let t73 = cat_w(t72, Z2);
			let t74 = words2(t71);
			stj_u64(x51, t73, |j| (x39 as *mut u8).add(t74[j] as usize * 1));
			let t75 = t60 * x54;
			let t76 = splat(2u32);
			let t77 = t75 + t76;
			let t78 = t60 * t77;
			let t79 = t64 + t78;
			let t80: R<2> = lo(x48[0]);
			let t81 = cat_w(t80, Z2);
			let t82 = words2(t79);
			stj_u64(x51, t81, |j| (x39 as *mut u8).add(t82[j] as usize * 1));
			let t83 = t60 * x54;
			let t84 = splat(3u32);
			let t85 = t83 + t84;
			let t86 = t60 * t85;
			let t87 = t64 + t86;
			let t88: R<2> = lo(x49[0]);
			let t89 = cat_w(t88, Z2);
			let t90 = words2(t87);
			stj_u64(x51, t89, |j| (x39 as *mut u8).add(t90[j] as usize * 1));
			let t91 = t60 * x54;
			let t92 = splat(4u32);
			let t93 = t91 + t92;
			let t94 = t60 * t93;
			let t95 = t64 + t94;
			let t96: R<2> = lo(x47[1]);
			let t97 = cat_w(t96, Z2);
			let t98 = words2(t95);
			stj_u64(x51, t97, |j| (x39 as *mut u8).add(t98[j] as usize * 1));
			let t99 = t60 * x54;
			let t100 = splat(5u32);
			let t101 = t99 + t100;
			let t102 = t60 * t101;
			let t103 = t64 + t102;
			let t104: R<2> = lo(x47[2]);
			let t105 = cat_w(t104, Z2);
			let t106 = words2(t103);
			stj_u64(x51, t105, |j| (x39 as *mut u8).add(t106[j] as usize * 1));
			let t107 = t60 * x54;
			let t108 = splat(6u32);
			let t109 = t107 + t108;
			let t110 = t60 * t109;
			let t111 = t64 + t110;
			let t112: R<2> = lo(x48[1]);
			let t113 = cat_w(t112, Z2);
			let t114 = words2(t111);
			stj_u64(x51, t113, |j| (x39 as *mut u8).add(t114[j] as usize * 1));
			let t115 = t60 * x54;
			let t116 = splat(7u32);
			let t117 = t115 + t116;
			let t118 = t60 * t117;
			let t119 = t64 + t118;
			let t120: R<2> = lo(x48[2]);
			let t121 = cat_w(t120, Z2);
			let t122 = words2(t119);
			stj_u64(x51, t121, |j| (x39 as *mut u8).add(t122[j] as usize * 1));
		}
		x41 = x41 + x52_4;
		x45 = x45.wrapping_add(x31);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		return;
	} else {
		let t123 = iota(x30);
		let t124 = cne_r(t123, t16);
		let t125 = live & t124;
		{
			live = live & !t125;
		}
		if any(&live) {
			let t126: R<4>;
			if ((x43) != (4294967295u32)) {
				let t127: R<4>;
				let t128 = bits(&live);
				let mut t129 = [0u32; 16];
				let mut t130 = t128;
				while t130 != 0 {
					let j = t130.trailing_zeros() as usize;
					t130 &= t130 - 1;
					let t131 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x38, x43, x37_8);
					let t132: u64 = t131 as u64;
					t129[j] = t132 as u32;
					t129[8 + j] = (t132 >> 32) as u32;
				}
				t127 = regs4(t129);
				t126 = t127;
			} else {
				t126 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t133 = words4(t126);
			let t134 = bits(&live);
			if t134 != 0 { let j = 31 - t134.leading_zeros() as usize; (x39.wrapping_add(336usize) as *mut i64).write_unaligned(((t133[8 + j] as u64) << 32 | t133[j] as u64) as i64); }
			let t135 = bits(&live);
			let t136 = words2(x41);
			let mut t137 = t135;
			while t137 != 0 {
				let j = t137.trailing_zeros() as usize;
				t137 &= t137 - 1;
				ie0bf86c1849e04e2(l, lid0, x39, t136[j]);
			}
			(x39.wrapping_add(344usize) as *mut u64).write_unaligned(x44 as u64);
			let t138 = splat(64u32);
			let t139 = t138 * x41;
			let t140 = splat(32u32);
			let t141 = t140 + t139;
			let t142 = bits(&live);
			if t142 != 0 {
			    let j = 31 - t142.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t141)[j]);
			}
		}
	}
}

/// `merge_sort_inner`.
pub(super) unsafe fn i67597fdd5192e41c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x34_16 = Z2;
	let mut x34_0 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t14);
		let t22 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t21, 208);
		let t23 = i0e803e4e02e5bcfa(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t22, x32);
		let t24 = splat(4u32);
		let t25 = t24 * t23;
		let t26 = x34_16 + t25;
		let t27: R<2> = lo(t26);
		let t28 = x34_0 + cat_w(t27, Z2);
		sta_u32(t28, live, t1);
	}
}

/// `px_word`.
pub(super) unsafe fn i67c4fd54a45ab1bb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i74cc5bcae0ac2465(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = splat(5u32);
	let t4 = t3 * x2;
	let t5 = splat(x3);
	let t6 = t4 + t5;
	let t7 = t1 * t6;
	let t8 = t2 + t7;
	let t9: R<2> = lo(t8);
	let t10 = x0 + cat_w(t9, Z2);
	res = lda_u32(t10, live);
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i67dd53fcad225994(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i91ca331e6f84430f(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i91ca331e6f84430f(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `merge_header_items_n`.
#[inline]
pub(super) unsafe fn i67eccfaeba461e29(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_rhead`.
pub(super) unsafe fn i683b2cbf1e3ae082(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4e5e03d51a50f3d7(l, lid0, live, a0, x1, 4u32);
	if ((t0) != (4294967295u32)) {
		res = i4e5e03d51a50f3d7(l, lid0, live, a0, x1, 2u32);
		return res;
	}
	let t1 = i42e73497ad22bcfd(l, lid0, live, x0.wrapping_add(208usize));
	if !(t1) {
		res = i4e5e03d51a50f3d7(l, lid0, live, a0, x1, 3u32);
		return res;
	}
	res = id36ce466eb85d1b0(l, lid0, live, a0, x1, x2, x3);
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i6845239a470c3bea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ia4ac07dfdbc72a06(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `wave_join_count_items_inner`.
pub(super) unsafe fn i684d461ba2dc1576(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i022359755f975b52(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i022359755f975b52(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `enc_region`.
pub(super) unsafe fn i68732970d93581a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(words2(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5 = t4 + x2;
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
	}
}

/// `sk_page_at`.
pub(super) unsafe fn i68763132ef77cfc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2 = t0 & t1;
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4 = t2 & t3;
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8: R<2> = lo(x2);
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = bsl_r(t7, t9, t5);
	}
	res = t5;
	return res;
}

/// `phase_encplan`.
pub(super) unsafe fn i68a602e33f77a052(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x28 = [0u8; 12];
	let mut x29 = [0u8; 12];
	let mut x36 = [0u8; 64];
	let mut x37 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x9, mut x26, mut x31, mut x35] = [Z2; 4];
	let [mut x30, mut x33, mut x24_0, mut x24_8] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(184usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = ib6441c6d05f1949b(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			let t1 = if8cd1d344a5c367a(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			i881b29b49688b8fd(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = ie0ed307f4b175115(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(240usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15 = x9 + t14;
				let t16: R<2>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = regs2(t18);
				} else {
					let t21 = ic93a6a85e86a1c42(l, lid0, t12, x0.wrapping_add(240usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i1d440f31c4de17c6(l, lid0, t12, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z2;
				let t24 = i7ad05e0c882b1f5c(l, lid0, t12, x1, x0.wrapping_add(240usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25 = !t24;
				let t26 = t12 & t25;
				{
					live = live & !t26;
				}
				let t27 = t12 & live;
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = t12 & live;
			}
			let t29 = t4 & live;
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = t31 & t32;
			if !any(&t31) { break; }
			let mut t33 = Z2;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<2>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = regs2(t36);
				} else {
					let t39 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = iedf2deec86078285(l, lid0, t31, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<2>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = regs2(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(240usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50 = t41 + t49;
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = iecdb796cd0d4e359(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58 = ceq_r(t56, t57);
				let mut t59 = Z2;
				let t60 = t31 & t58;
				let t61 = t31 & !t58;
				{
					let t62 = splat(2u32);
					t59 = bsl_r(t60, t62, t59);
				}
				{
					let t63 = Z2;
					t59 = bsl_r(t61, t63, t59);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66 = ceq_r(t65, t57);
				let mut t67 = Z2;
				let t68 = t31 & t66;
				let t69 = t31 & !t66;
				{
					let t70 = splat(x15);
					t67 = bsl_r(t68, t70, t67);
				}
				{
					let t71 = Z2;
					t67 = bsl_r(t69, t71, t67);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = i05a51f3ecb90cf55(l, lid0, t31, x1, x0.wrapping_add(240usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74 = !t73;
				let t75 = t31 & t74;
				{
					live = live & !t75;
				}
				let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
				if any(&t76) {
					t33 = t33 | t76;
				}
			}
			let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					let t83 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i1d440f31c4de17c6(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = iedf2deec86078285(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = bsl_w(t77, t92, x24_0);
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = bsl_w(t77, t93, x24_8);
				x25 = (x0.wrapping_add(240usize).wrapping_add(64usize) as *const u32).read_unaligned();
				let t94: R<2>;
				let t95 = bits(&t77);
				if t95.count_ones() <= 2 {
					let mut t96 = [0u32; 8];
					let mut t97 = t95;
					while t97 != 0 {
						let j = t97.trailing_zeros() as usize;
						t97 &= t97 - 1;
						let t98 = idafac2e6b2f1e769(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t96[j] = t98;
					}
					t94 = regs2(t96);
				} else {
					let t99 = idafac2e6b2f1e769(l, lid0, t77, x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
					t94 = splat(t99);
				}
				x26 = t94;
				let mut t100 = splat(if x25 > 16u32 { u32::MAX } else { 0 });
				if (((x25) > (16u32))) {
					t100 = ge64s(x24_8, x24_0);
				}
				let t101 = x24_8 - x24_0;
				let t102 = ge64(t101, splat64(1u64.wrapping_shl(18u64 as u32)));
				let t103 = t100 & t102;
				let t104 = t103 & t77;
				if any(&t104) {
					x27 = 3u32;
					if any(&t77) { core::ptr::write_bytes((x28.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { core::ptr::write_bytes((x29.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32); }
					let t105: R<2>;
					let t106 = bits(&t77);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 8];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t107[j] = t109;
						}
						t105 = regs2(t107);
					} else {
						let t110 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t105 = splat(t110);
					}
					let t111 = idbb4e8ae1c9577cd(l, lid0, t77, x0, x13, 0u32, x25, t105);
					let t112 = i2fa48f0af4ef86ad(l, lid0, t77, t111.as_ptr(), 4294967295u32);
					let t113 = i3e465b6921b1ab87(l, lid0, t77, t112.as_ptr());
					let t114: R<4>;
					let t115 = bits(&t77);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i7e41c95dae8e91a7(l, lid0, splat(u32::MAX), t113.as_ptr());
							let t119: u64 = t118;
							t116[j] = t119 as u32;
							t116[8 + j] = (t119 >> 32) as u32;
						}
						t114 = regs4(t116);
					} else {
						let t120 = i7e41c95dae8e91a7(l, lid0, t77, t113.as_ptr());
						t114 = splat64(t120);
					}
					let t121 = t114 + splat64(128u64);
					x30 = bsl_w(t77, t121, x30);
					let t122 = Z2;
					let t123 = cne_r(x26, t122);
					let t124 = t77 & t123;
					let mut t125: R<2> = t123;
					if any(&t124) {
						let t126: R<2>;
						let t127 = bits(&t124);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = icb354077985fd1f4(l, lid0, splat(u32::MAX), x0, x13, x25);
								t128[j] = vgetq_lane_u32::<0>(t130[0]);
							}
							t126 = regs2(t128);
						} else {
							t126 = icb354077985fd1f4(l, lid0, t124, x0, x13, x25);
						}
						t125 = bsl_r(t124, t126, t125);
					}
					x31 = t125;
					x32 = 0u32;
					't131: loop {
						if !(x32 < 3u32) { break; }
						't132: {
							let t133 = ceq_r(x26, t122);
							let t134: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x32 > 0u32 { u32::MAX } else { 0 }), t133[r])));
							let t135 = splat(2u32);
							let t136 = cne_r(x26, t135);
							let t137: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x32 == 1u32 { u32::MAX } else { 0 }), t136[r])));
							let t138 = t137 & x31;
							let t139 = t134 | t138;
							let t140 = t139 & t77;
							if any(&t140) {
								break 't132;
							}
							let t141 = splat64(0u64);
							x33 = bsl_w(t77, t141, x33);
							x34 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							loop {
								if !(x34 < ((x29.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
								let t142: R<2>;
								let t143 = bits(&t77);
								if t143.count_ones() <= 2 {
									let mut t144 = [0u32; 8];
									let mut t145 = t143;
									while t145 != 0 {
										let j = t145.trailing_zeros() as usize;
										t145 &= t145 - 1;
										let t146 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, x34);
										t144[j] = t146;
									}
									t142 = regs2(t144);
								} else {
									let t147 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, x34);
									t142 = splat(t147);
								}
								let t148 = idbb4e8ae1c9577cd(l, lid0, t77, x0, x13, x34, x25, t142);
								let t149 = i2fa48f0af4ef86ad(l, lid0, t77, t148.as_ptr(), 4294967295u32);
								let t150 = i3e465b6921b1ab87(l, lid0, t77, t149.as_ptr());
								let t151: R<4>;
								let t152 = bits(&t77);
								if t152.count_ones() <= 2 {
									let mut t153 = [0u32; 16];
									let mut t154 = t152;
									while t154 != 0 {
										let j = t154.trailing_zeros() as usize;
										t154 &= t154 - 1;
										let t155 = i7e41c95dae8e91a7(l, lid0, splat(u32::MAX), t150.as_ptr());
										let t156: u64 = t155;
										t153[j] = t156 as u32;
										t153[8 + j] = (t156 >> 32) as u32;
									}
									t151 = regs4(t153);
								} else {
									let t157 = i7e41c95dae8e91a7(l, lid0, t77, t150.as_ptr());
									t151 = splat64(t157);
								}
								let t158 = t151 + splat64(128u64);
								let t159 = x33 + t158;
								x33 = bsl_w(t77, t159, x33);
								let t160 = x34;
								x34 = x34.wrapping_add(1u32);
							}
							let t161 = lt64(x33, x30);
							let t162 = t161 & t77;
							if any(&t162) {
								x30 = bsl_w(t77, x33, x30);
								x27 = x32;
							}
						}
						let t163 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					let t164: R<2>;
					let t165 = bits(&t77);
					if t165.count_ones() <= 2 {
						let mut t166 = [0u32; 8];
						let mut t167 = t165;
						while t167 != 0 {
							let j = t167.trailing_zeros() as usize;
							t167 &= t167 - 1;
							let t168 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t166[j] = t168;
						}
						t164 = regs2(t166);
					} else {
						let t169 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t164 = splat(t169);
					}
					let t170 = splat(88u32);
					let t171 = t164 + t170;
					let t172 = ix_on(t77, t171);
					let t173 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t172, 1);
					x35 = cne_r(t173, t122);
					let t174 = splat(2u32);
					let t175 = cne_r(x26, t174);
					let t176: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x27 == 1u32 { u32::MAX } else { 0 }), t175[r])));
					let t177 = t176 & x35;
					let t178 = !t177;
					let t179: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x27 < 3u32 { u32::MAX } else { 0 }), t178[r])));
					let t180 = t179 & t77;
					if any(&t180) {
						let t181: R<2>;
						let t182 = bits(&t77);
						if t182.count_ones() <= 2 {
							let mut t183 = [0u32; 8];
							let mut t184 = t182;
							while t184 != 0 {
								let j = t184.trailing_zeros() as usize;
								t184 &= t184 - 1;
								let t185: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t186 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t185);
								t183[j] = t186;
							}
							t181 = regs2(t183);
						} else {
							let t187: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t188 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t187);
							t181 = splat(t188);
						}
						let t189 = i1d440f31c4de17c6(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t181);
						if any(&t77) { core::ptr::copy(t189.as_ptr(), (x36.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t190: *const u8;
						if ((x27) == (1u32)) {
							t190 = x36.as_mut_ptr() as *const u8;
						} else {
							let t191: R<2>;
							let t192 = bits(&t77);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 8];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t196 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t195);
									t193[j] = t196;
								}
								t191 = regs2(t193);
							} else {
								let t197: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t198 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t197);
								t191 = splat(t198);
							}
							let t199 = i1d440f31c4de17c6(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t191);
							t190 = t199.as_ptr();
						}
						let t200: *const u8;
						if ((x27) == (1u32)) {
							t200 = x36.as_mut_ptr() as *const u8;
						} else {
							let t201: R<2>;
							let t202 = bits(&t77);
							if t202.count_ones() <= 2 {
								let mut t203 = [0u32; 8];
								let mut t204 = t202;
								while t204 != 0 {
									let j = t204.trailing_zeros() as usize;
									t204 &= t204 - 1;
									let t205: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t206 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t205);
									t203[j] = t206;
								}
								t201 = regs2(t203);
							} else {
								let t207: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t208 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t207);
								t201 = splat(t208);
							}
							let t209 = i1d440f31c4de17c6(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t201);
							t200 = t209.as_ptr();
						}
						if any(&t77) { core::ptr::copy(t200, (x37.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t210: R<4>;
						let t211 = bits(&t77);
						if t211.count_ones() <= 2 {
							let mut t212 = [0u32; 16];
							let mut t213 = t211;
							while t213 != 0 {
								let j = t213.trailing_zeros() as usize;
								t213 &= t213 - 1;
								let t214 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
								let t215: u64 = t214;
								t212[j] = t215 as u32;
								t212[8 + j] = (t215 >> 32) as u32;
							}
							t210 = regs4(t212);
						} else {
							let t216 = i9c96b105f4263a37(l, lid0, t77, x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
							t210 = splat64(t216);
						}
						let t217: R<4>;
						let t218 = bits(&t77);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 16];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
								let t222: u64 = t221;
								t219[j] = t222 as u32;
								t219[8 + j] = (t222 >> 32) as u32;
							}
							t217 = regs4(t219);
						} else {
							let t223 = i9c96b105f4263a37(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							t217 = splat64(t223);
						}
						let t224 = lt64(t210, t217);
						let t225 = t224 & t77;
						if any(&t225) {
							if any(&t77) { core::ptr::copy(x36.as_mut_ptr() as *const u8, (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(x37.as_mut_ptr() as *const u8, (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							let t226: u32;
							if ((x27) == (1u32)) {
								t226 = 0u32;
							} else {
								t226 = 18u32;
							}
							x20 = t226;
							let t227: u32;
							if ((x27) == (0u32)) {
								t227 = 0u32;
							} else {
								t227 = 1u32;
							}
							x21 = t227;
							x22 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t228: u32;
							if ((x27) == (1u32)) {
								t228 = 0u32;
							} else {
								t228 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
							}
							x23 = t228;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t229 = i5b6438573790a039(l, lid0, t77, x1, x0.wrapping_add(240usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t230 = !t229;
				let t231 = t77 & t230;
				{
					live = live & !t231;
				}
				let t232: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t33[r])));
				if any(&t232) {
					let mut t233 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t234 = i5b6438573790a039(l, lid0, t232, x1, x0.wrapping_add(240usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t233 = !t234;
					}
					let t235 = t232 & t233;
					{
						live = live & !t235;
					}
				}
			}
			let t236 = t31 & live;
			let t237 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = t31 & live;
		}
		if any(&live) {
			x38 = 0u32;
			let mut t238 = live;
			loop {
				let t239 = splat(if x38 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t238 = t238 & t239;
				if !any(&t238) { break; }
				x39 = x12.wrapping_add(x38.wrapping_mul(200u32));
				let t240: R<2>;
				let t241 = bits(&t238);
				if t241.count_ones() <= 2 {
					let mut t242 = [0u32; 8];
					let mut t243 = t241;
					while t243 != 0 {
						let j = t243.trailing_zeros() as usize;
						t243 &= t243 - 1;
						let t244 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 0u32);
						t242[j] = t244;
					}
					t240 = regs2(t242);
				} else {
					let t245 = if8cd1d344a5c367a(l, lid0, t238, x0.wrapping_add(240usize), x38, 0u32);
					t240 = splat(t245);
				}
				let t246 = i1d440f31c4de17c6(l, lid0, t238, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t240);
				let t247 = i5b6438573790a039(l, lid0, t238, x1, x0.wrapping_add(240usize), x39.wrapping_add(8u32), t246.as_ptr(), 1u32, x38, 0u32, 0u32, arg5);
				let t248 = !t247;
				let t249 = t238 & t248;
				{
					live = live & !t249;
				}
				let t250 = t238 & live;
				if any(&t250) {
					let t251: R<2>;
					let t252 = bits(&t250);
					if t252.count_ones() <= 2 {
						let mut t253 = [0u32; 8];
						let mut t254 = t252;
						while t254 != 0 {
							let j = t254.trailing_zeros() as usize;
							t254 &= t254 - 1;
							let t255 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 1u32);
							t253[j] = t255;
						}
						t251 = regs2(t253);
					} else {
						let t256 = if8cd1d344a5c367a(l, lid0, t250, x0.wrapping_add(240usize), x38, 1u32);
						t251 = splat(t256);
					}
					let t257 = i1d440f31c4de17c6(l, lid0, t250, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t251);
					let t258 = i5b6438573790a039(l, lid0, t250, x1, x0.wrapping_add(240usize), x39.wrapping_add(72u32), t257.as_ptr(), 1u32, x38, 1u32, 0u32, arg5);
					let t259 = !t258;
					let t260 = t250 & t259;
					{
						live = live & !t260;
					}
					let t261 = t250 & live;
					if any(&t261) {
						let t262: R<2>;
						let t263 = bits(&t261);
						if t263.count_ones() <= 2 {
							let mut t264 = [0u32; 8];
							let mut t265 = t263;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
								let t267 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t266, 0u32, 0u32);
								t264[j] = t267;
							}
							t262 = regs2(t264);
						} else {
							let t268: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
							let t269 = ic93a6a85e86a1c42(l, lid0, t261, x0.wrapping_add(240usize), t268, 0u32, 0u32);
							t262 = splat(t269);
						}
						let t270 = i1d440f31c4de17c6(l, lid0, t261, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t262);
						let t271: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
						let t272 = i5b6438573790a039(l, lid0, t261, x1, x0.wrapping_add(240usize), x39.wrapping_add(136u32), t270.as_ptr(), 0u32, t271, 0u32, 0u32, arg5);
						let t273 = !t272;
						let t274 = t261 & t273;
						{
							live = live & !t274;
						}
					}
				}
				let t275 = t238 & live;
				let t276 = x38;
				x38 = x38.wrapping_add(1u32);
				t238 = t238 & live;
			}
		}
	}
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i68a7b422a8f795be(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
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

/// `state_get`.
#[inline]
pub(super) unsafe fn i68c77dd4f62c132e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia01bca86c389cfd9(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i70e4e772d8b70194(l, lid0, live, x0b, x0i, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i696299ebbf3bc874(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `cache_sizes`.
pub(super) unsafe fn i69825a8425b8a772(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `px_word`.
#[inline]
pub(super) unsafe fn i69957f11a11cb526(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ifecf60dd9925c101(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i69fb0dbee3ba0dd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4 = t0 & t3;
		if any(&t4) {
			t2 = t2 | t4;
		}
		let t5: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t5, t6, res);
				live = live & !t5;
			}
			let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t2[r])));
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = bsl_w(t7, t9, res);
				live = live & !t7;
			}
		}
		let t10 = t0 & live;
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t12, res);
		live = live & !live;
	}
	res
}

/// `px_hash_row`.
pub(super) unsafe fn i6a4358f724cee2bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x2 | t0;
	let t2 = splat(2654435769u32);
	x4 = t2 ^ t1;
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))));
		let t4 = splat(1u32);
		let t5 = t3 & t4;
		let t6 = Z2;
		let t7 = cne_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<4>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = words4(x0);
				let t12 = words2(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = regs4(t13);
			} else {
				let t17 = splat(x5);
				t9 = i1c5ec8f209decd30(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<2>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = words2(x4);
				let t21 = words4(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				t18 = i025fb9e8d7c8f80d(l, lid0, t8, x4, t9);
			}
			x4 = bsl_r(t8, t18, x4);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x4 ^ t26;
	return res;
}

/// `wv_end`.
pub(super) unsafe fn i6a4693e6cc2f6804(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x6 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x7 = ice037572c33bfb1c(l, lid0, live, x0, x6, x4);
	let t1 = if0a5a4c89b79c623(l, lid0, live, x0, x7);
	let t2 = i3abc32d4dd4c7f9e(l, lid0, live, t1);
	if !(t2) {
		res = splat(4294967295u32);
		return res;
	}
	let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x7);
	if ((t3) == (8u32)) {
		res = splat(4294967294u32);
		return res;
	}
	let t4 = splat(4294967295u32);
	x9 = t4;
	let t5 = ic9e63fa5ddec24e2(l, lid0, live, x0, x6);
	if ((t5) == (0u32)) {
		let t6 = i62155d9512bf46fa(l, lid0, live, x0, x6);
		x8 = splat((x0.wrapping_add((t6.wrapping_add(44u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t7 = i363b06b5ed58c25c(l, lid0, live, x0, x7);
		x9 = i2b9699e1792e407b(l, lid0, live, x1, t7);
		let t8 = ceq_r(x9, t4);
		let t9 = live & !t8;
		let mut t10: R<2> = t8;
		if any(&t9) {
			let t11: R<2>;
			let t12 = bits(&t9);
			if t12.count_ones() <= 2 {
				let t13 = words2(x9);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t13[j], 4u32);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				let t17 = splat64(x1 as usize as u64);
				t11 = iac98e9ce7091c25a(l, lid0, t9, t17, x9, 4u32);
			}
			let t18 = ceq_r(t11, t4);
			t10 = bsl_r(t9, t18, t10);
		}
		let t19 = live & t10;
		{
			let t20 = splat(4294967293u32);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21: R<2>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = words2(x9);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t23[j], 4u32);
					t24[j] = t26;
				}
				t21 = regs2(t24);
			} else {
				let t27 = splat64(x1 as usize as u64);
				t21 = iac98e9ce7091c25a(l, lid0, live, t27, x9, 4u32);
			}
			x8 = t21;
		}
	}
	if any(&live) {
		let t28 = ceq_r(x8, t4);
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t30 = splat(x5);
		let t31 = cne_r(t29, t30);
		let t32 = t28 | t31;
		let t33 = live & t32;
		{
			res = bsl_r(t33, t4, res);
			live = live & !t33;
		}
		if any(&live) {
			let t34 = cne_r(x9, t4);
			let t35 = live & t34;
			let mut t36: R<2> = t34;
			if any(&t35) {
				let t37: R<2>;
				let t38 = bits(&t35);
				if t38.count_ones() <= 2 {
					let mut t39 = [0u32; 8];
					let mut t40 = t38;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, x7);
						t39[j] = if t41 { u32::MAX } else { 0 };
					}
					t37 = regs2(t39);
				} else {
					let t42 = i6e4935fbf878fea9(l, lid0, t35, x0, x7);
					t37 = splat(if t42 { u32::MAX } else { 0 });
				}
				t36 = bsl_r(t35, t37, t36);
			}
			let t43 = live & t36;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x9);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t46[j], 7u32);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x1 as usize as u64);
					t44 = iac98e9ce7091c25a(l, lid0, t43, t50, x9, 7u32);
				}
				x10 = t44;
				let t51 = ceq_r(x10, t4);
				let mut t52 = Z2;
				let t53 = t43 & t51;
				let t54 = t43 & !t51;
				{
					t52 = bsl_r(t53, t4, t52);
				}
				if any(&t54) {
					let t55: R<2>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let t57 = words2(x10);
						let mut t58 = [0u32; 8];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t57[j], 4u32);
							t58[j] = t60;
						}
						t55 = regs2(t58);
					} else {
						let t61 = splat64(x1 as usize as u64);
						t55 = iac98e9ce7091c25a(l, lid0, t54, t61, x10, 4u32);
					}
					t52 = bsl_r(t54, t55, t52);
				}
				x11 = t52;
				let t62 = ceq_r(x11, t4);
				let t63: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
				let t64 = splat(x5);
				let t65 = cne_r(t63, t64);
				let t66 = t62 | t65;
				let t67 = t43 & t66;
				{
					let t68 = splat(4294967292u32);
					res = bsl_r(t67, t68, res);
					live = live & !t67;
				}
			}
			if any(&live) {
				let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
				res = bsl_r(live, t69, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `phase_pstarts`.
pub(super) unsafe fn i6a60246e55c6eeca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = iab223fa3e2dc7c8e(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = iab223fa3e2dc7c8e(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = bsl_r(t3, t8, t4);
	}
	let mut t9 = Z2;
	let t10 = live & t4;
	let t11 = live & !t4;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t1, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t15 + cat_w(t20, Z2);
	sta_u32(t21, live, t9);
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i6a77f5b9a2577c76(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(48u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `delta_runs_slots`.
pub(super) unsafe fn i6a8e7296763d5c50(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `sk_decode_cleared`.
#[inline]
pub(super) unsafe fn i6abda03154240219(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i9977fc3fe2ed5117(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i6ace19d42906bf5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x0, x1);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `own_bloom_hash`.
pub(super) unsafe fn i6b62c68e47dc3494(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x7: u32 = 0;
	let mut x4 = Z2;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i2b3d2f33c87cdced(l, lid0, live, x1, x2);
	let t0 = i23cceac276089d8e(l, lid0, live, x1, x2, 0u32);
	x5 = i03ec347f477c009f(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2 = cgt_r(x4, t1);
	let t3 = live & t2;
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6 = clt_r(t5, x4);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7: R<2>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = words4(x1);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i439450e6d7138323(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = regs2(t11);
			} else {
				t7 = i23cceac276089d8e(l, lid0, t4, x1, x2, x7);
			}
			let t14 = i03ec347f477c009f(l, lid0, t4, x0b, x0i, x3, t7);
			let t15 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t4)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x6)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t14)))));
			x6 = bsl_w(t4, t15, x6);
			let t16 = t4 & live;
			let t17 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t18 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t3)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x6)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
		x5 = bsl_w(t3, t18, x5);
	}
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x5)))));
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i6b6cfd36ef32df75(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = id9eb3594225b1eb4(l, lid0, live, x0, x1, x2, x3);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t2)))));
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `wv_key_hash`.
pub(super) unsafe fn i6c15fcd49abe2c1a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words2(x2);
				let mut x2_j: u32 = t6[j];
				let t7 = words2(x3);
				let mut x3_j: u32 = t7[j];
				let mut x4_j: u32 = x4;
				let t8 = words4(x5);
				let mut x5_j: u64 = (t8[8 + j] as u64) << 32 | t8[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t9 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t10 = words2(x3);
				t10[j] = x3_j as u32;
				x3 = regs2(t10);
				let mut t11 = words4(x5);
				t11[j] = x5_j as u32;
				t11[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t11);
			}
			break;
		}
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<2> = lo(x5);
		let t15 = x3 ^ t14;
		let t16 = splat(2246822519u32);
		let t17 = t15 * t16;
		x3 = bsl_r(t1, t17, x3);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<2> = lo(t18);
		let t20 = x3 ^ t19;
		let t21 = splat(3266489917u32);
		let t22 = t20 * t21;
		x3 = bsl_r(t1, t22, x3);
		let t23 = t1 & live;
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t25;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i6c6cbda842359405(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

