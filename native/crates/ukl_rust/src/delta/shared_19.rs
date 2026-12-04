//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_gate_pick_items_inner`.
pub(super) unsafe fn i64c732d2d042e440(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8cc4a3385e38cb12(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8cc4a3385e38cb12(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_bloom_clear`.
#[inline]
pub(super) unsafe fn i64d6ece3a8b3b436(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
	let mut live = splat(u32::MAX);
	let t0 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), (x2.wrapping_add(220usize) as *const u32).read_unaligned());
	let t1 = i0364c46fd3f8f4b1(l, lid0, splat(u32::MAX), x1, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), t0, x3);
	(x1.wrapping_add((t1 as u64) as usize) as *mut u64).write_unaligned(0u64);
}

/// `rows_init`.
pub(super) unsafe fn i65137e85482f52db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `replace_rows_header_items_inner`.
pub(super) unsafe fn i651b7f47676a2455(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7e8ae8518216e1b7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7e8ae8518216e1b7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_crows`.
pub(super) unsafe fn i6549bc509e090438(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: i64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as i64;
	x3 = x2.wrapping_add(((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as i32) as i64);
	if ((x2) == (x3)) {
		res = 0u32;
		return res;
	}
	let t0: u32;
	if ((x2) > (0i64)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	let t1: u32;
	if ((x3) > (0i64)) {
		t1 = 1u32;
	} else {
		t1 = 0u32;
	}
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_name`.
#[inline]
pub(super) unsafe fn i655228825d41843c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64);
	let t1 = lda_u32(t0, live);
	res = cat_w(lo(t1), Z2);
	return res;
}

/// `consolidate_enc_items_inner`.
pub(super) unsafe fn i655c5636333f87a3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iee4efeacb91cc54e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iee4efeacb91cc54e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_fn_word`.
#[inline]
pub(super) unsafe fn i657de812c9cb1233(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_room_entry`.
pub(super) unsafe fn i658754f944624619(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: &mut R<2>, x5: &mut R<2>) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x1, x2, 3u32);
	x6 = (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x6.wrapping_shr(28u32 as u32) != 9u32;
	if !t1 {
		t1 = (x6 & 268435455u32) == 0u32;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let t2 = i42df9b8a8d868343(l, lid0, live, x1, x2, 0u32);
	x7 = ice037572c33bfb1c(l, lid0, live, x0, (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x7);
	let mut t4: bool = t3 != 9u32;
	if !t4 {
		let t5 = ia8c1ceacce0f0c69(l, lid0, live, x0, x7);
		t4 = t5 == 4294967295u32;
	}
	if t4 {
		res = 0i32 != 0;
		return res;
	}
	let t6 = ia8c1ceacce0f0c69(l, lid0, live, x0, x7);
	let t7 = splat(t6);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t7, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	let t8 = splat(4u32);
	let t9 = t8 + (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0];
	let t10 = splat64(x1 as usize as u64);
	let t11 = splat(x2);
	let t12 = i3440cf059c1b5924(l, lid0, live, t10, t11, t9);
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	res = 1i32 != 0;
	return res;
}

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

/// `layer_of`.
pub(super) unsafe fn i65a42414a609f36e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i09ae6b003498f218(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t6 = words4(x2);
		let t7 = bits(&t5);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = words4(x2);
		let t9 = bits(&t5);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = words4(x2);
		let t11 = bits(&t5);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t18 = bits(&t5);
		if t18 != 0 {
		    let j = 31 - t18.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(words2(t12)[j]);
		}
		let t19: R<2>;
		let t20 = bits(&t5);
		if t20.count_ones() <= 2 {
			let t21 = words4(x0);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i66b3d4aeaecfe11a(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t19 = ic22eaedf5ac4dfc6(l, lid0, t5, x0, t25);
		}
		let t26 = bits(&t5);
		if t26 != 0 {
		    let j = 31 - t26.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t19)[j]);
		}
		let t27: R<2>;
		let t28 = bits(&t5);
		if t28.count_ones() <= 2 {
			let t29 = words4(x2);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			t27 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t33 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t34 = t33 + t27;
		let t35 = bits(&t5);
		if t35 != 0 {
		    let j = 31 - t35.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t34)[j]);
		}
		let t36 = x2 + splat64(344u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
		let t39 = bits(&t5);
		if t39 != 0 {
		    let j = 31 - t39.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t38)[j]);
		}
		let t40 = x2 + splat64(348u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t43 = bits(&t5);
		if t43 != 0 {
		    let j = 31 - t43.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t42)[j]);
		}
		let t44 = x2 + splat64(344u64);
		let t45: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t46 = t44 + splat64(48u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t45[j].wrapping_add(48u64 as u64 as usize));
		let t48 = words4(t46);
		let t49 = bits(&t5);
		if t49 != 0 { let j = 31 - t49.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t50 = words2(t5);
		for j in 0..8 { if t50[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t51 = x2 + splat64(336u64);
		let t52: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
		let t54 = x2 + t53;
		let t55 = words4(t54);
		let t56 = bits(&live);
		if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t55[8 + j] as u64) << 32 | t55[j] as u64) as u64 as usize as *const u8); }
		let t57 = x2 + splat64(344u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words4(t60);
		let t62 = bits(&live);
		if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t61[8 + j] as u64) << 32 | t61[j] as u64) as u64 as usize as *const u8); }
		let t63 = x2 + splat64(352u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words4(t66);
		let t68 = bits(&live);
		if t68 != 0 { let j = 31 - t68.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8); }
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let mut t71 = [0u32; 8];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t71[j] = t73;
			}
			t69 = regs2(t71);
		} else {
			let t74 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t69 = splat(t74);
		}
		let t75 = bits(&live);
		if t75 != 0 {
		    let j = 31 - t75.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(words2(t69)[j]);
		}
		let t76 = x2 + splat64(444u64);
		let t77: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
		let t79 = bits(&live);
		if t79 != 0 {
		    let j = 31 - t79.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(words2(t78)[j]);
		}
		let mut t80 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t81 = x2 + splat64(392u64);
			let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
			t80 = ne64(t83, splat64(0u64));
		}
		let mut t84 = Z4;
		let t85 = live & t80;
		let t86 = live & !t80;
		{
			let t87 = x2 + splat64(392u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
			let t90 = x2 + t89;
			t84 = bsl_w(t85, t90, t84);
		}
		{
			let t91 = splat64(0u64);
			t84 = bsl_w(t86, t91, t84);
		}
		let t92 = words4(t84);
		let t93 = bits(&live);
		if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8); }
		let t94: R<2>;
		let t95 = bits(&live);
		if t95.count_ones() <= 2 {
			let t96 = words4(x2);
			let mut t97 = [0u32; 8];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8);
				t97[j] = t99;
			}
			t94 = regs2(t97);
		} else {
			t94 = i46ef57e543a83427(l, lid0, live, x2);
		}
		let t100 = bits(&live);
		if t100 != 0 {
		    let j = 31 - t100.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(words2(t94)[j]);
		}
		let t101: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t101 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t101 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t101); }
		let t102 = x2 + splat64(432u64);
		let t103: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t104 = ldj_u32(|j| (t103[j] as *const u8) as *const u8);
		let t105 = bits(&live);
		if t105 != 0 {
		    let j = 31 - t105.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(words2(t104)[j]);
		}
		let t106 = x2 + splat64(436u64);
		let t107: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
		let t109 = bits(&live);
		if t109 != 0 {
		    let j = 31 - t109.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(words2(t108)[j]);
		}
		let t110 = x2 + splat64(432u64);
		let t111: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t112 = t110 + splat64(48u64);
		let t113: [usize; 8] = core::array::from_fn(|j| t111[j].wrapping_add(48u64 as u64 as usize));
		let t114 = words4(t112);
		let t115 = bits(&live);
		if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t114[8 + j] as u64) << 32 | t114[j] as u64) as u64 as usize as *const u8); }
		let t116 = words2(live);
		for j in 0..8 { if t116[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i65c908e235b0a876(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ibe852b655bbfc2dc(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i65d3f2a85b7d1d24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ia54a9013a1cc19ff(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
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

/// `wave_gate_gate_items_inner`.
pub(super) unsafe fn i65e6943efa843cdc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i32aadc4e87456110(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i32aadc4e87456110(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_present`.
pub(super) unsafe fn i662f12c2e3e1f2ff(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = i95cd6686e9ce86b8(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t4, 120);
	let t6: R<2> = lo(t5);
	let t7 = lt64s(cat_w(t6, Z2), x9);
	let t8 = t2 & t7;
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			t11 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t16, 120);
		let t18: R<2> = lo(t17);
		let t19 = eq64(x9, cat_w(t18, Z2));
		x10 = t11 & t19;
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = i95cd6686e9ce86b8(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = bsl_w(t20, t24, x11[t25]);
			let t26 = t20 & live;
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = ie5b688f596212d6b(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z2;
		let t29 = ceq_r(x13, t28);
		let t30 = live & t29;
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t30, t31, res);
			live = live & !t30;
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33 = x13 & t32;
			let t34 = cne_r(t33, t28);
			let t35 = live & t34;
			{
				let t36 = !x10;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38 = x13 & t37;
				x14 = t38 - t1;
				let t39 = live & x7;
				let mut t40: R<2> = x7;
				if any(&t39) {
					let t41: R<2>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = words2(x4);
						let mut t44 = [0u32; 8];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t43[j]);
							t44[j] = t46;
						}
						t41 = regs2(t44);
					} else {
						t41 = ib02e2bdb232ec22f(l, lid0, t39, x2b, x2i, x4);
					}
					let t47 = cge_r(x14, t41);
					t40 = bsl_r(t39, t47, t40);
				}
				let t48 = live & t40;
				let mut t49: R<2> = t40;
				if any(&t48) {
					let t50: R<2>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = words2(x4);
						let mut t53 = [0u32; 8];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t52[j]);
							t53[j] = t55;
						}
						t50 = regs2(t53);
					} else {
						t50 = i1d90177fe1bf76b0(l, lid0, t48, x2b, x2i, x4);
					}
					let t56 = clt_r(x14, t50);
					t49 = bsl_r(t48, t56, t49);
				}
				let t57 = live & t49;
				let mut t58: R<2> = t49;
				if any(&t57) {
					let t59: R<2>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 8];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = regs2(t61);
					} else {
						t59 = idc387e634f61b641(l, lid0, t57, x2b, x2i);
					}
					let t64 = t57 & !t59;
					let mut t65: R<2> = t59;
					if any(&t64) {
						let t66: R<4>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = words4(x0);
							let t69 = words2(x4);
							let mut t70 = [0u32; 16];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[8 + j] = (t73 >> 32) as u32;
							}
							t66 = regs4(t70);
						} else {
							t66 = i267111b96051d50f(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<2>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = words4(t66);
							let t77 = words2(x14);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = regs2(t78);
						} else {
							t74 = i3a9a1e2bf6fa96be(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t74[r]), vreinterpretq_s32_u32(t81[r]))));
						t65 = bsl_r(t64, t82, t65);
					}
					t58 = bsl_r(t57, t65, t58);
				}
				res = bsl_r(live, t58, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i665256d72dba2bc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(1u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `layer_end`.
pub(super) unsafe fn i6660b36bab760404(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i75e0822080ef6781(l, lid0, live, x1);
		return res;
	}
	let t1 = i155e2e3d3c310fd2(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i66a2dcf97008e82b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = splat(x1);
	let t5 = clt_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = x3 + t2;
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(x1);
		t6 = bsl_r(t8, t10, t6);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x6, x4);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = cne_r(x6, t0);
		let t14 = t11 & t13;
		let mut t15: R<2> = t13;
		if any(&t14) {
			let t16 = i4b30c8fc9936e08b(l, lid0, t14, x0, x6, x2);
			t15 = bsl_r(t14, t16, t15);
		}
		let mut t17 = Z2;
		let t18 = t11 & t15;
		let t19 = t11 & !t15;
		{
			let t20 = splat(1u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = Z2;
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = x5 + t17;
		x5 = bsl_r(t11, t22, x5);
		let t23 = t11 & live;
		let t24 = splat(1u32);
		let t25 = x6 + t24;
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i66b001245f125e5d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_start`.
pub(super) unsafe fn i66b3d4aeaecfe11a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = if760e5411abc21d8(l, lid0, live, x0, x3);
		let t1 = idd17666eae9f8eed(l, lid0, live, x4);
		if !(t1) {
			let t2 = i6660b36bab760404(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = ib982d6185cf64269(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = ia1d39e564367d042(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

/// `killed_above`.
pub(super) unsafe fn i66fc32f778e3a2d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = idc347772174dacfc(l, lid0, live, x0, x1, x3);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6 = clt_r(t5, x1);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7 = i5908cac83b4beef2(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t12, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i6757b2bf0b357443(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i67a59793b4c671ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i37d8bae8a687f37a(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i67b9bdc4ea8e86ce(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i07894f43a3499c32(l, lid0, live, x0);
	return res;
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

/// `wv_adder`.
pub(super) unsafe fn i67def9cfcde437ab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7 = cle_r(t6, x3);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			let t15 = splat(x4);
			t8 = i72803df6c5acb82f(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<2>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = ic0feac778f5355a9(l, lid0, t5, x0, x5);
		}
		let t23 = ceq_r(t16, x2);
		let t24 = t5 & t23;
		{
			res = bsl_r(t24, x5, res);
			live = live & !t24;
		}
		let t25 = t5 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `probe_val`.
pub(super) unsafe fn i67f0783701390ef3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = eq64(t1, splat64(0u64));
	let t3 = live & t2;
	{
		let t4: R<4>;
		if ((x1) == (0u32)) {
			let t5 = x0 + splat64(96u64);
			t4 = lda_u64(t5, t3);
		} else {
			let t6 = x0 + splat64(104u64);
			t4 = lda_u64(t6, t3);
		}
		res = bsl_w(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t7 = x0 + splat64(132u64);
		let t8 = lda_u32(t7, live);
		let t9 = splat(4294967295u32);
		let t10 = cne_r(t8, t9);
		let t11 = live & t10;
		{
			let t12 = x0 + splat64(8u64);
			let t13 = lda_u64(t12, t11);
			let t14 = x0 + splat64(132u64);
			let t15 = lda_u32(t14, t11);
			let t16 = splat(8u32.wrapping_mul(x1));
			let t17 = t15 + t16;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			let t20 = lda_u64(t19, t11);
			res = bsl_w(t11, t20, res);
			live = live & !t11;
		}
		if any(&live) {
			let t21 = x0 + splat64(8u64);
			let t22 = lda_u64(t21, live);
			let t23 = x0 + splat64(128u64);
			let t24 = lda_u32(t23, live);
			let t25 = x0 + splat64(120u64);
			let t26 = lda_u64(t25, live);
			let t27 = shr64(t26, (4u32.wrapping_mul(x1) as u64) as u32);
			let t28: R<2> = lo(t27);
			let t29 = splat(15u32);
			let t30 = t28 & t29;
			let t31: R<4>;
			let t32 = bits(&live);
			if t32.count_ones() <= 2 {
				let t33 = words4(t22);
				let t34 = words2(t24);
				let t35 = words2(t30);
				let mut t36 = [0u32; 16];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					let t39: u64 = t38 as u64;
					t36[j] = t39 as u32;
					t36[8 + j] = (t39 >> 32) as u32;
				}
				t31 = regs4(t36);
			} else {
				t31 = i1c5ec8f209decd30(l, lid0, live, t22, t24, t30);
			}
			res = bsl_w(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_of`.
pub(super) unsafe fn i67fb54258533faf9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 192]; 8] {
	let mut x4 = [[0u8; 192]; 8];
	let mut live = k;
	let mut res: [[u8; 192]; 8] = [[0u8; 192]; 8];
	if !any(&live) { return res; }
	let t0 = ia03c8e1ff5d46667(l, lid0, live, x0b, x0i, x2);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 80); } }
	let t2 = words2(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = ic7aab19cdb1ec431(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words2(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t13[j] as usize * 192));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *const [u8; 192]).read_unaligned(); } }
	return res;
}

/// `phase_bloom_open`.
pub(super) unsafe fn i68316b089353d6af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ie887d30dd9d84611(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i86be5c68b4e5ff9a(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9 = t8 * x6;
		let t10 = splat(64u32);
		x8 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12 = ceq_r(x7, t11);
		let t13 = ceq_r(x8, t11);
		let t14 = t12 | t13;
		let t15 = t0 & t14;
		{
			live = live & !t15;
		}
		let t16 = t0 & live;
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = words2(x7);
				let t19 = words2(x8);
				let t20 = words2(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<2>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i189b1b28db1003b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i189b1b28db1003b4(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28 = t8 * t22;
			let t29 = splat(400u32);
			let t30 = t29 + t28;
			let t31 = cat_w(lo(x7), Z2);
			let t32 = words2(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33 = t0 & live;
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

