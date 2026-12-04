//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_free`.
pub(super) unsafe fn i88a97e9b578f12f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
		if (((x0.wrapping_add((((x1).wrapping_add((4u32).wrapping_mul((8u32).wrapping_add((4u32).wrapping_mul(x2))))) as u64) as usize) as *const u32).read_unaligned()) == (6u32)) {
			res = 1i32 != 0;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn i88c0b97016114b8f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i62b1e5b831c7d3bd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i62b1e5b831c7d3bd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_w64`.
pub(super) unsafe fn i89189c3cbb151930(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x2;
	let t2 = x1 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = t0 * x2;
	let t6 = x1 + t5;
	let t7 = t6 + t0;
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `plan_lines_list_items_inner`.
pub(super) unsafe fn i892f8ec7e7f9901f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9830c0e16388d197(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9830c0e16388d197(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_stats_items_n`.
pub(super) unsafe fn i895478b2d0236b90(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i6bcabdf1de04efc4(l, lid0, live, t0.as_ptr(), x8);
		t4 = i3985493897ff55d0(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_join_write_items_inner`.
pub(super) unsafe fn i895556df423efaad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5291b4b61331818a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5291b4b61331818a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_find`.
pub(super) unsafe fn i8960b2ba5249c205(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ie32be1697073410c(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i7506fa05222d6e60(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i89797665f8fe9946(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i25e50bbb5e62829e(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `runs_row_digest`.
pub(super) unsafe fn i89841401eb335ebe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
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
			let t14 = words4(x2);
			let t15 = words4(t3);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t14[8 + j] as u64) << 32 | t14[j] as u64, (t15[8 + j] as u64) << 32 | t15[j] as u64);
				let t19: u64 = t18;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t12 = regs4(t16);
		} else {
			let t20 = splat64(0u64);
			t12 = icc0936314fd6ce59(l, lid0, t0, t20, 0u32, x2, t3);
		}
		x2 = bsl_w(t0, t12, x2);
		let t21 = t0 & live;
		let t22 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t23 = splat64(0u64);
	let t24 = splat64(24301u64);
	res = icc0936314fd6ce59(l, lid0, live, t23, 0u32, x2, t24);
	return res;
}

/// `house_hash_items_n`.
#[inline]
pub(super) unsafe fn i89e4729458b60a54(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i1985c62cc6a5e372(l, lid0, live, x1, arg0, x2);
	res = ib982d6185cf64269(l, lid0, live, t0);
	return res;
}

/// `rel_open`.
pub(super) unsafe fn i8a5a805716a06496(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: u32, x5: bool) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4 = cgt_r(x6, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, x6, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10 = t9 * x7;
	let t11 = splat(8u32);
	x9 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t10, t11);
	x10 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(x9, t12);
	let t14 = ceq_r(x10, t12);
	let t15 = t13 | t14;
	let t16 = live & t15;
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20 = clt_r(t19, x6);
			t18 = t18 & t20;
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22 = x9 + t21;
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words2(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26 = x9 + t25;
			let t27 = t26 + t11;
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words2(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30 = t18 & live;
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33 = x10 + t32;
			let t34 = splat64(0u64);
			let t35 = words2(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37 = x3 + t36;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words2(t37);
			let t40 = words2(x9);
			let t41 = words2(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44 = x3 + t43;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words2(t44);
			let t47 = words2(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			i56bee6919b727b41(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50 = t11 * x7;
			x13 = i9768c76b245be2e4(l, lid0, live, arg5, x2, t50, t11);
			let t51 = ceq_r(x13, t12);
			let t52 = live & t51;
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t52, t53, res);
				live = live & !t52;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56 = clt_r(t55, x7);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58 = x13 + t57;
					let t59 = splat64(0u64);
					let t60 = words2(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61 = t54 & live;
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64 = x3 + t63;
				let t65 = t11 * x6;
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = words2(t64);
					let t68 = words2(x13);
					let t69 = words2(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t71, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_wide_grid`.
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `sk_atomic_add`.
#[inline]
pub(super) unsafe fn i8a7bcc05fe540ca0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) {
	let mut live = k;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i1e5b5188ef48fa5e(l, lid0, live, t4, x1);
}

/// `clif_t_hop`.
pub(super) unsafe fn i8a8c7af9727968ec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = if09668606600aa7b(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 2) as *mut R<2>));
	let t6 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t5, t6);
	return res;
}

/// `ord_of`.
pub(super) unsafe fn i8ad9f81663debd9f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 144] {
	let mut x5 = [0u8; 144];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = i73e42819266dde6d(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 80); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(x3_12);
	let t3 = i131a5e37e2071bfb(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i8b0385c426083316(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = i12dd8b8c50acfd93(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `wave_source_count_items_inner`.
pub(super) unsafe fn i8b06bfc0dab4d922(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e985ed3fe41e709(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e985ed3fe41e709(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_hash`.
pub(super) unsafe fn i8b0e142c3b13ecea(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn i8b128791e3b0804f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i57ef14194d3e33ab(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i57ef14194d3e33ab(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_rank_inner`.
pub(super) unsafe fn i8b34e331075a00c2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t13 = i66a2dcf97008e82b(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(t12);
		let t17 = t16 + t15;
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words2(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `ord_a0`.
pub(super) unsafe fn i8bdebdaeceff3e6f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
pub(super) unsafe fn i8c42ab8d187c551f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn i8c494c0a927cd598(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: bool = false;
	let mut x29: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x56: u32 = 0;
	let mut x65: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x14, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x32, mut x33, mut x34, mut x35, mut x37, mut x38, mut x40, mut x44, mut x46, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x59, mut x60, mut x61, mut x62, mut x63, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82, mut x83, mut x85, mut x87, mut x88, mut x89, mut x90] = [Z2; 54];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x19, mut x20, mut x27, mut x31, mut x42, mut x45, mut x47, mut x48, mut x49, mut x50, mut x58, mut x72, mut x78, mut x86] = [Z4; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z2;
		x8 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t9);
		x11 = i2a5db1b8d6465127(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		x14 = t1;
		x15 = t1;
		x16 = t7;
		x17 = t7;
		x18 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x19 = t24;
		x20 = t24;
		x21 = ic5e006752864de91(l, lid0, live, x0, x8, x9, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26 = cne_r(x21, t1);
			t25 = t25 & t26;
			if !any(&t25) { break; }
			x19 = i13051206617fb895(l, lid0, t25, x0, x21);
			x20 = i01879d3765351561(l, lid0, t25, x0, x21);
			x18 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = ib22974c45b223b2c(l, lid0, t25, t5, t27, x21, t28);
			let t30 = ne64(t29, x12);
			let t31 = t25 & t30;
			{
				let t32 = x17;
				x17 = x17 - t31;
				let t33 = cgt_r(x3, t7);
				let t34 = ceq_r(x17, x3);
				let t35 = t33 & t34;
				let t36 = t31 & t35;
				{
					x14 = bsl_r(t36, x21, x14);
					x15 = bsl_r(t36, x16, x15);
				}
			}
			let t37 = x16;
			x16 = x16 - t25;
			let t38 = t25 & live;
			x21 = ic5e006752864de91(l, lid0, t38, x0, x8, x9, x18, x19, x20);
		}
		let t39 = !x11;
		let t40 = x17 + t8;
		let t41 = ceq_r(x3, t40);
		x22 = t39 & t41;
		let t42 = splat64(((-1i32) as i64) as u64);
		let t43 = splat64(((-1i32) as i64) as u64);
		x23 = i0c81ca542bd82f83(l, lid0, live, x0, x8, x9, t42, t43);
		let t44: R<2> = lo(x8);
		let t45 = x4 + t7;
		let t46 = words2(t45);
		stj_u32(live, t44, |j| (x1 as *mut u8).add(t46[j] as usize * 1));
		let t47: R<2> = lo(x9);
		let t48 = splat(4u32);
		let t49 = x4 + t48;
		let t50 = words2(t49);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x10);
		let t52 = splat(8u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55 = i56da840f40612e81(l, lid0, live, x0, x8);
		let t56 = splat(12u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(16u32);
		let t60 = x4 + t59;
		let t61 = words2(t60);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let mut t62 = Z2;
		let t63 = live & x11;
		let t64 = live & !x11;
		{
			t62 = bsl_r(t63, t7, t62);
		}
		{
			let mut t65 = Z2;
			let t66 = t64 & x22;
			let t67 = t64 & !x22;
			{
				t65 = bsl_r(t66, t9, t65);
			}
			{
				t65 = bsl_r(t67, t8, t65);
			}
			t62 = bsl_r(t64, t65, t62);
		}
		let t68 = splat(20u32);
		let t69 = x4 + t68;
		let t70 = words2(t69);
		stj_u32(live, t62, |j| (x1 as *mut u8).add(t70[j] as usize * 1));
		let mut t71 = Z2;
		let t72 = live & x22;
		let t73 = live & !x22;
		{
			t71 = bsl_r(t72, t8, t71);
		}
		{
			t71 = bsl_r(t73, t7, t71);
		}
		let t74 = x16 + t71;
		let t75 = splat(24u32);
		let t76 = x4 + t75;
		let t77 = words2(t76);
		stj_u32(live, t74, |j| (x1 as *mut u8).add(t77[j] as usize * 1));
		let t78 = splat(28u32);
		let t79 = x4 + t78;
		let t80 = words2(t79);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(32u32);
		let t82 = x4 + t81;
		let t83 = words2(t82);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(36u32);
		let t85 = x4 + t84;
		let t86 = words2(t85);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(40u32);
		let t88 = x4 + t87;
		let t89 = words2(t88);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(44u32);
		let t91 = x4 + t90;
		let t92 = words2(t91);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		x24 = t56;
		x25 = t7;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t93 = live & x22;
		if any(&t93) {
			let t94 = t48 * x24;
			let t95 = x4 + t94;
			let t96 = splat(7u32);
			let t97 = words2(t95);
			stj_u32(t93, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
			let t98: R<2> = lo(x10);
			let t99 = x24 + t8;
			let t100 = t48 * t99;
			let t101 = x4 + t100;
			let t102 = words2(t101);
			stj_u32(t93, t98, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103 = x24 + t9;
			let t104 = t48 * t103;
			let t105 = x4 + t104;
			let t106 = words2(t105);
			stj_u32(t93, x23, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107 = splat(3u32);
			let t108 = x24 + t107;
			let t109 = t48 * t108;
			let t110 = x4 + t109;
			let t111 = splat(511u32);
			let t112 = words2(t110);
			stj_u32(t93, t111, |j| (x1 as *mut u8).add(t112[j] as usize * 1));
			let t113 = x24 + t48;
			let t114 = t48 * t113;
			let t115 = x4 + t114;
			let t116 = words2(t115);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = splat(5u32);
			let t118 = x24 + t117;
			let t119 = t48 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(6u32);
			let t123 = x24 + t122;
			let t124 = t48 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t93, t7, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			x28 = t7;
			x29 = 0u32;
			let mut t127 = t93;
			loop {
				let t128 = splat(x29);
				let t129 = clt_r(t128, x23);
				t127 = t127 & t129;
				if !any(&t127) { break; }
				let t130 = splat64(((-1i32) as i64) as u64);
				let t131 = splat64(((-1i32) as i64) as u64);
				let t132 = splat(x29);
				x30 = i56ad833411b3f4b2(l, lid0, t127, x0, x8, x9, t130, t131, t132);
				let t133 = ceq_r(x30, t1);
				let t134 = t127 & t133;
				{
					res = bsl_r(t134, t52, res);
					live = live & !t134;
				}
				let t135 = t127 & live;
				if any(&t135) {
					let t136 = cat_w(lo(x30), Z2);
					x32 = iff197201f43448af(l, lid0, t135, x0, x8, t136, &mut x31);
					x33 = t7;
					let t137 = x24 + t52;
					let t138 = splat(4u32.wrapping_mul(x29));
					x34 = t137 + t138;
					let t139 = t48 * x34;
					let t140 = x4 + t139;
					let t141 = words2(t140);
					stj_u32(t135, t7, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
					let t142 = ceq_r(x32, t8);
					let t143 = t135 & t142;
					if any(&t143) {
						let t144: R<2>;
						let t145 = bits(&t143);
						if t145.count_ones() <= 2 {
							let t146 = words2(x4);
							let t147 = words2(x34);
							let t148 = words4(x31);
							let mut t149 = [0u32; 8];
							let mut t150 = t145;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t146[j], t147[j], ((t148[8 + j] as u64) << 32 | t148[j] as u64) as i64);
								t149[j] = t151;
							}
							t144 = regs2(t149);
						} else {
							t144 = i54bcb1da4862f156(l, lid0, t143, x1, x4, x34, x31);
						}
						x35 = t144;
						let t152 = cne_r(x35, t1);
						let t153 = t143 & t152;
						if any(&t153) {
							x32 = bsl_r(t153, t107, x32);
							let t154 = x35 + t8;
							let t155 = t48 * t154;
							let t156 = x4 + t155;
							let t157 = ix_on(t153, t156);
							let t158 = ld_u32(x1 as *const u8, t157, 1);
							x33 = bsl_r(t153, t158, x33);
						}
						let t159 = t143 & !t152;
						{
							let t160: R<2>;
							let t161 = bits(&t159);
							if t161.count_ones() <= 2 {
								let mut t162 = [0u32; 8];
								let mut t163 = t161;
								while t163 != 0 {
									let j = t163.trailing_zeros() as usize;
									t163 &= t163 - 1;
									let t164 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
									t162[j] = t164;
								}
								t160 = regs2(t162);
							} else {
								let t165 = i1810c14a5cd977f1(l, lid0, t159, 0u32, 254u32, x29);
								t160 = splat(t165);
							}
							x33 = bsl_r(t159, t160, x33);
						}
					}
					let t166 = t135 & !t142;
					if any(&t166) {
						let t167 = ceq_r(x32, t122);
						let t168 = t166 & t167;
						{
							res = bsl_r(t168, t122, res);
							live = live & !t168;
						}
						let t169 = t166 & !t167;
						if any(&t169) {
							let t170 = ceq_r(x32, t7);
							let t171 = t169 & t170;
							{
								res = bsl_r(t171, t52, res);
								live = live & !t171;
							}
						}
					}
					let t172 = t135 & live;
					if any(&t172) {
						let t173 = ceq_r(x32, t48);
						let t174 = ceq_r(x32, t117);
						let t175 = t173 | t174;
						let t176 = t172 & t175;
						{
							let t177 = splat(1u32.wrapping_shl(x29 as u32));
							let t178 = x28 | t177;
							x28 = bsl_r(t176, t178, x28);
						}
						let t179 = t48 * x34;
						let t180 = x4 + t179;
						let t181 = words2(t180);
						stj_u32(t172, x32, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
						let t182 = x34 + t8;
						let t183 = t48 * t182;
						let t184 = x4 + t183;
						let t185 = words2(t184);
						stj_u32(t172, x33, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<2> = lo(x31);
						let t187 = x34 + t9;
						let t188 = t48 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t172, t186, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191 = shr64(x31, 32u64 as u32);
						let t192: R<2> = lo(t191);
						let t193 = x34 + t107;
						let t194 = t48 * t193;
						let t195 = x4 + t194;
						let t196 = words2(t195);
						stj_u32(t172, t192, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
					}
				}
				let t197 = t127 & live;
				let t198 = x29;
				x29 = x29.wrapping_add(1u32);
				t127 = t127 & live;
			}
			let t199 = t93 & live;
			if any(&t199) {
				let t200 = x24 + t96;
				let t201 = t48 * t200;
				let t202 = x4 + t201;
				let t203 = words2(t202);
				stj_u32(t199, x28, |j| (x1 as *mut u8).add(t203[j] as usize * 1));
				let t204 = t48 * x23;
				let t205 = t52 + t204;
				let t206 = x24 + t205;
				x24 = bsl_r(t199, t206, x24);
				x25 = bsl_r(t199, t8, x25);
				let t207 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = bsl_r(t199, t207, x26);
			}
		}
		if any(&live) {
			x36 = 0u32;
			let mut t208 = live;
			loop {
				let t209 = splat(x36);
				let t210 = clt_r(t209, x16);
				t208 = t208 & t210;
				if !any(&t208) { break; }
				x37 = t1;
				let t211 = cne_r(x14, t1);
				let t212: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t211[r])));
				let t213 = t208 & t212;
				{
					x37 = bsl_r(t213, x15, x37);
				}
				let t214 = t208 & !t212;
				if any(&t214) {
					let t215 = cne_r(x14, t1);
					let t216: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x36 > 0u32 { u32::MAX } else { 0 }), t215[r])));
					x38 = t216 | x22;
					x39 = 0u32;
					let mut t217 = t214;
					loop {
						let t218 = splat(x39);
						let t219 = clt_r(t218, x16);
						let t220 = ceq_r(x37, t1);
						let t221 = t219 & t220;
						let t222 = t221 & x38;
						t217 = t217 & t222;
						if !any(&t217) { break; }
						let t223 = shr64(x27, (x39 as u64) as u32);
						let t224 = lo(t223) & t8;
						let t225 = eq64(cat_w(t224, Z2), splat64(0u64));
						let t226 = t217 & t225;
						let mut t227: R<2> = t225;
						if any(&t226) {
							let t228 = splat(x39);
							let t229 = i872f4f810860ad31(l, lid0, t226, x0, x8, x9, t228);
							let t230 = i91e9beef720d8ef2(l, lid0, t226, x0, x1, x4, x24, x8, x9, t229, x11, x22, x10);
							t227 = bsl_r(t226, t230, t227);
						}
						let t231 = t217 & t227;
						{
							let t232 = splat(x39);
							x37 = bsl_r(t231, t232, x37);
						}
						let t233 = t217 & live;
						let t234 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					x40 = cne_r(x37, t1);
					x41 = 0u32;
					let mut t235 = t214;
					loop {
						let t236 = bits(&t235);
						if t236.count_ones() <= 2 {
							let mut t237 = t236;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = words2(x16);
								let mut x16_j: u32 = t238[j];
								let t239 = words4(x27);
								let mut x27_j: u64 = (t239[8 + j] as u64) << 32 | t239[j] as u64;
								let t240 = words2(x37);
								let mut x37_j: u32 = t240[j];
								let mut x41_j: u32 = x41;
								loop {
									let mut t241: bool = x41_j < x16_j;
									if t241 {
										t241 = x37_j == 4294967295u32;
									}
									if !t241 { break; }
									if (((((x27_j).wrapping_shr((((x41_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x37_j = x41_j;
									}
									let t242 = x41_j;
									x41_j = x41_j.wrapping_add(1u32);
								}
								let mut t243 = words2(x37);
								t243[j] = x37_j as u32;
								x37 = regs2(t243);
							}
							break;
						}
						let t244 = splat(x41);
						let t245 = clt_r(t244, x16);
						let t246 = ceq_r(x37, t1);
						let t247 = t245 & t246;
						t235 = t235 & t247;
						if !any(&t235) { break; }
						let t248 = shr64(x27, (x41 as u64) as u32);
						let t249 = lo(t248) & t8;
						let t250 = eq64(cat_w(t249, Z2), splat64(0u64));
						let t251 = t235 & t250;
						{
							let t252 = splat(x41);
							x37 = bsl_r(t251, t252, x37);
						}
						let t253 = t235 & live;
						let t254 = x41;
						x41 = x41.wrapping_add(1u32);
					}
					let t255 = cne_r(x37, t1);
					let t256 = splat(if x7 { u32::MAX } else { 0 });
					let t257 = t255 & t256;
					let t258 = !x40;
					let t259 = t257 & t258;
					let t260 = t214 & t259;
					if any(&t260) {
						let t261 = i872f4f810860ad31(l, lid0, t260, x0, x8, x9, x37);
						let t262 = splat(a2);
						x42 = ib22974c45b223b2c(l, lid0, t260, t5, t262, t261, t48);
						let t263 = ne64(x42, x12);
						let t264 = ne64(x42, x13);
						let t265 = t263 & t264;
						let t266 = t260 & t265;
						if any(&t266) {
							x37 = bsl_r(t266, t1, x37);
							x43 = 0u32;
							let mut t267 = t266;
							loop {
								let t268 = ceq_r(x37, t1);
								let t269: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x43 < 64u32 { u32::MAX } else { 0 }), t268[r])));
								t267 = t267 & t269;
								if !any(&t267) { break; }
								let t270 = splat(x43);
								let t271 = x6 + t270;
								let t272 = ix_on(t267, t271);
								x44 = ld_u8(x5 as *const u8, t272, 1);
								let t273 = clt_r(x44, x16);
								let mut t274 = Z4;
								let t275 = t267 & t273;
								let t276 = t267 & !t273;
								if any(&t275) {
									let t277 = i872f4f810860ad31(l, lid0, t275, x0, x8, x9, x44);
									let t278 = ib22974c45b223b2c(l, lid0, t275, t5, t262, t277, t48);
									t274 = bsl_w(t275, t278, t274);
								}
								{
									t274 = bsl_w(t276, x12, t274);
								}
								x45 = t274;
								let t279 = clt_r(x44, x16);
								let t280: R<2> = lo(x44);
								let t281 = shrv64(x27, t280);
								let t282 = lo(t281) & t8;
								let t283 = eq64(cat_w(t282, Z2), splat64(0u64));
								let t284 = t279 & t283;
								let t285 = ne64(x45, x12);
								let t286 = t284 & t285;
								let t287 = ne64(x45, x13);
								let t288 = t286 & t287;
								let t289 = t267 & t288;
								{
									x37 = bsl_r(t289, x44, x37);
								}
								let t290 = t267 & live;
								let t291 = x43;
								x43 = x43.wrapping_add(1u32);
							}
						}
					}
				}
				let t292: R<2> = lo(x37);
				let t293 = shlv64(splat64(1u64), t292);
				x27 = x27 | t293;
				x46 = i872f4f810860ad31(l, lid0, t208, x0, x8, x9, x37);
				x47 = i13051206617fb895(l, lid0, t208, x0, x46);
				x48 = i01879d3765351561(l, lid0, t208, x0, x46);
				let t294 = splat(a2);
				x49 = ib22974c45b223b2c(l, lid0, t208, t5, t294, x46, t48);
				let t295 = splat(5u32);
				x50 = ib22974c45b223b2c(l, lid0, t208, t5, t294, x46, t295);
				x51 = i0c81ca542bd82f83(l, lid0, t208, x0, x8, x9, x47, x48);
				let t296 = cne_r(x14, t1);
				x52 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t296[r])));
				let t297 = ceq_r(x14, t1);
				let t298 = eq64(x49, x12);
				let t299 = t297 | t298;
				let mut t300 = Z2;
				let t301 = t208 & t299;
				let t302 = t208 & !t299;
				{
					t300 = bsl_r(t301, t7, t300);
				}
				{
					let mut t303 = Z2;
					let t304 = t302 & x52;
					let t305 = t302 & !x52;
					{
						t303 = bsl_r(t304, t9, t303);
					}
					{
						let t306 = clt_r(x37, x15);
						let mut t307 = Z2;
						let t308 = t305 & t306;
						let t309 = t305 & !t306;
						{
							t307 = bsl_r(t308, t48, t307);
						}
						{
							let t310 = splat(3u32);
							t307 = bsl_r(t309, t310, t307);
						}
						t303 = bsl_r(t305, t307, t303);
					}
					t300 = bsl_r(t302, t303, t300);
				}
				x53 = t300;
				x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x56 = 0u32;
				let mut t311 = t208;
				loop {
					let t312 = splat(x56);
					let t313 = clt_r(t312, x51);
					t311 = t311 & t313;
					if !any(&t311) { break; }
					let t314 = splat(x56);
					x57 = i56ad833411b3f4b2(l, lid0, t311, x0, x8, x9, x47, x48, t314);
					let t315 = ceq_r(x57, t1);
					let t316 = t311 & t315;
					{
						res = bsl_r(t316, t52, res);
						live = live & !t316;
					}
					let t317 = t311 & live;
					if any(&t317) {
						let t318 = cat_w(lo(x57), Z2);
						x59 = iff197201f43448af(l, lid0, t317, x0, x8, t318, &mut x58);
						let t319 = ceq_r(x59, t7);
						let t320 = t317 & t319;
						{
							res = bsl_r(t320, t52, res);
							live = live & !t320;
						}
						let t321 = t317 & live;
						if any(&t321) {
							let t322 = ceq_r(x59, t8);
							let t323 = t321 & t322;
							let mut t324: R<2> = t322;
							if any(&t323) {
								let t325: R<2>;
								let t326 = bits(&t323);
								if t326.count_ones() <= 2 {
									let t327 = words2(x4);
									let t328 = words2(x24);
									let t329 = words4(x58);
									let mut t330 = [0u32; 8];
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										let t332 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t327[j], t328[j], ((t329[8 + j] as u64) << 32 | t329[j] as u64) as i64);
										t330[j] = t332;
									}
									t325 = regs2(t330);
								} else {
									t325 = i54bcb1da4862f156(l, lid0, t323, x1, x4, x24, x58);
								}
								let t333 = ceq_r(t325, t1);
								t324 = bsl_r(t323, t333, t324);
							}
							let t334 = t321 & t324;
							{
								let t335 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = bsl_r(t334, t335, x54);
							}
							let t336 = splat(6u32);
							let t337 = ceq_r(x59, t336);
							let t338 = t321 & t337;
							{
								let t339 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = bsl_r(t338, t339, x55);
							}
						}
					}
					let t340 = t311 & live;
					let t341 = x56;
					x56 = x56.wrapping_add(1u32);
					t311 = t311 & live;
				}
				let t342 = t208 & live;
				if any(&t342) {
					let t343 = eq64(x49, x12);
					let mut t344 = Z2;
					let t345 = t342 & t343;
					let t346 = t342 & !t343;
					{
						t344 = bsl_r(t345, t1, t344);
					}
					if any(&t346) {
						let t347: R<2>;
						let t348 = bits(&t346);
						if t348.count_ones() <= 2 {
							let t349 = words4(x50);
							let t350 = words2(x51);
							let mut t351 = [0u32; 8];
							let mut t352 = t348;
							while t352 != 0 {
								let j = t352.trailing_zeros() as usize;
								t352 &= t352 - 1;
								let t353 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t349[8 + j] as u64) << 32 | t349[j] as u64) as i64, t350[j]);
								t351[j] = t353;
							}
							t347 = regs2(t351);
						} else {
							let t354 = splat64(x1 as usize as u64);
							t347 = iec951196566f6949(l, lid0, t346, t354, x50, x51);
						}
						t344 = bsl_r(t346, t347, t344);
					}
					x60 = t344;
					x63 = t7;
					let t355 = eq64(x49, x12);
					let t356 = t342 & t355;
					if any(&t356) {
						x64 = t1;
						x65 = 0u32;
						let mut t357 = t356;
						loop {
							let t358 = ceq_r(x64, t1);
							let t359: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x65 < 6u32 { u32::MAX } else { 0 }), t358[r])));
							t357 = t357 & t359;
							if !any(&t357) { break; }
							let t360: R<4>;
							let t361 = bits(&t357);
							if t361.count_ones() <= 2 {
								let mut t362 = [0u32; 16];
								let mut t363 = t361;
								while t363 != 0 {
									let j = t363.trailing_zeros() as usize;
									t363 &= t363 - 1;
									let t364 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
									let t365: u64 = t364 as u64;
									t362[j] = t365 as u32;
									t362[8 + j] = (t365 >> 32) as u32;
								}
								t360 = regs4(t362);
							} else {
								let t366 = i2d811dd0d40d6ed8(l, lid0, t357, x1, 7u32.wrapping_add(x65));
								t360 = splat64(t366 as u64);
							}
							let t367 = ne64(t360, splat64(0i64 as u64));
							let t368 = t357 & t367;
							let mut t369: R<2> = t367;
							if any(&t368) {
								let t370: R<4>;
								let t371 = bits(&t368);
								if t371.count_ones() <= 2 {
									let mut t372 = [0u32; 16];
									let mut t373 = t371;
									while t373 != 0 {
										let j = t373.trailing_zeros() as usize;
										t373 &= t373 - 1;
										let t374 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
										let t375: u64 = t374 as u64;
										t372[j] = t375 as u32;
										t372[8 + j] = (t375 >> 32) as u32;
									}
									t370 = regs4(t372);
								} else {
									let t376 = i2d811dd0d40d6ed8(l, lid0, t368, x1, 7u32.wrapping_add(x65));
									t370 = splat64(t376 as u64);
								}
								let t377 = eq64(t370, x50);
								t369 = bsl_r(t368, t377, t369);
							}
							let t378 = t357 & t369;
							{
								let t379 = splat(x65);
								x64 = bsl_r(t378, t379, x64);
							}
							let t380 = t357 & live;
							let t381 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t382 = ceq_r(x64, t1);
						let t383 = t356 & t382;
						{
							let t384 = splat(7u32);
							res = bsl_r(t383, t384, res);
							live = live & !t383;
						}
						let t385 = t356 & live;
						if any(&t385) {
							let t386 = x54 | x55;
							let t387 = t385 & t386;
							{
								res = bsl_r(t387, t295, res);
								live = live & !t387;
							}
							let t388 = t385 & live;
							if any(&t388) {
								x61 = bsl_r(t388, t295, x61);
								x62 = bsl_r(t388, x64, x62);
							}
						}
					}
					let t389 = t342 & !t355;
					if any(&t389) {
						let t390 = eq64(x49, x13);
						let t391 = t389 & t390;
						if any(&t391) {
							let t392 = !x52;
							let t393 = t392 & x54;
							let t394 = t391 & t393;
							{
								res = bsl_r(t394, t48, res);
								live = live & !t394;
							}
							let t395 = t391 & live;
							if any(&t395) {
								let mut t396 = Z2;
								let t397 = t395 & x52;
								let t398 = t395 & !x52;
								{
									t396 = bsl_r(t397, t8, t396);
								}
								{
									t396 = bsl_r(t398, t48, t396);
								}
								x61 = bsl_r(t395, t396, x61);
								let t399 = ceq_r(x60, t1);
								let mut t400 = Z2;
								let t401 = t395 & t399;
								let t402 = t395 & !t399;
								{
									let t403 = splat(255u32);
									t400 = bsl_r(t401, t403, t400);
								}
								{
									t400 = bsl_r(t402, x60, t400);
								}
								x62 = bsl_r(t395, t400, x62);
								x63 = bsl_r(t395, t8, x63);
							}
						}
						let t404 = t389 & !t390;
						if any(&t404) {
							let t405 = !x11;
							let t406 = x55 & t405;
							let t407 = !x22;
							let t408 = t406 & t407;
							let t409 = x54 | t408;
							let t410 = t404 & !t409;
							let mut t411: R<2> = t409;
							if any(&t410) {
								let t412 = !x11;
								let t413 = t410 & t412;
								let mut t414: R<2> = t412;
								if any(&t413) {
									let t415 = eq64(x50, x10);
									let t416 = t413 & !t415;
									let mut t417: R<2> = t415;
									if any(&t416) {
										let t418 = i716b424fdf467c2e(l, lid0, t416, x0, x50);
										t417 = bsl_r(t416, t418, t417);
									}
									t414 = bsl_r(t413, t417, t414);
								}
								t411 = bsl_r(t410, t414, t411);
							}
							x66 = t411;
							let t419 = x66 & x26;
							let t420 = x52 | t419;
							let mut t421 = Z2;
							let t422 = t404 & t420;
							let t423 = t404 & !t420;
							{
								t421 = bsl_r(t422, t8, t421);
							}
							{
								let mut t424 = Z2;
								let t425 = t423 & x66;
								let t426 = t423 & !x66;
								{
									t424 = bsl_r(t425, t9, t424);
								}
								{
									let t427 = splat(3u32);
									t424 = bsl_r(t426, t427, t424);
								}
								t421 = bsl_r(t423, t424, t421);
							}
							x61 = bsl_r(t404, t421, x61);
							let t428 = ceq_r(x60, t1);
							let mut t429 = Z2;
							let t430 = t404 & t428;
							let t431 = t404 & !t428;
							{
								let t432 = splat(255u32);
								t429 = bsl_r(t430, t432, t429);
							}
							{
								t429 = bsl_r(t431, x60, t429);
							}
							x62 = bsl_r(t404, t429, x62);
						}
					}
					let t433 = t342 & live;
					if any(&t433) {
						x67 = t1;
						x68 = splat(255u32);
						let t434 = ceq_r(x61, t8);
						let t435 = ceq_r(x61, t9);
						let t436 = t434 | t435;
						let t437 = t433 & t436;
						if any(&t437) {
							let t438 = ceq_r(x60, t1);
							let mut t439 = Z2;
							let t440 = t437 & t438;
							let t441 = t437 & !t438;
							{
								t439 = bsl_r(t440, t1, t439);
							}
							if any(&t441) {
								let t442: R<2>;
								let t443 = bits(&t441);
								if t443.count_ones() <= 2 {
									let t444 = words2(x60);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
										t445[j] = t447;
									}
									t442 = regs2(t445);
								} else {
									t442 = i85d1fdb37ae7eb81(l, lid0, t441, x60);
								}
								t439 = bsl_r(t441, t442, t439);
							}
							x69 = t439;
							x70 = t1;
							let t448 = cne_r(x69, t1);
							let t449 = t437 & t448;
							if any(&t449) {
								x71 = i56ad833411b3f4b2(l, lid0, t449, x0, x8, x9, x47, x48, x69);
								let t450 = cne_r(x71, t1);
								let t451 = t449 & t450;
								let mut t452: R<2> = t450;
								if any(&t451) {
									let t453 = cat_w(lo(x71), Z2);
									let t454 = iff197201f43448af(l, lid0, t451, x0, x8, t453, &mut x72);
									let t455 = ceq_r(t454, t8);
									t452 = bsl_r(t451, t455, t452);
								}
								let t456 = t449 & t452;
								if any(&t456) {
									let t457: R<2>;
									let t458 = bits(&t456);
									if t458.count_ones() <= 2 {
										let t459 = words2(x4);
										let t460 = words2(x24);
										let t461 = words4(x72);
										let mut t462 = [0u32; 8];
										let mut t463 = t458;
										while t463 != 0 {
											let j = t463.trailing_zeros() as usize;
											t463 &= t463 - 1;
											let t464 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t459[j], t460[j], ((t461[8 + j] as u64) << 32 | t461[j] as u64) as i64);
											t462[j] = t464;
										}
										t457 = regs2(t462);
									} else {
										t457 = i54bcb1da4862f156(l, lid0, t456, x1, x4, x24, x72);
									}
									x73 = t457;
									let t465 = cne_r(x73, t1);
									let t466 = t456 & t465;
									if any(&t466) {
										let t467 = x73 + t8;
										let t468 = t48 * t467;
										let t469 = x4 + t468;
										let t470 = ix_on(t466, t469);
										x74 = ld_u32(x1 as *const u8, t470, 1);
										let t471: R<2>;
										let t472 = bits(&t466);
										if t472.count_ones() <= 2 {
											let t473 = words2(x74);
											let mut t474 = [0u32; 8];
											let mut t475 = t472;
											while t475 != 0 {
												let j = t475.trailing_zeros() as usize;
												t475 &= t475 - 1;
												let t476 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t473[j]);
												t474[j] = t476;
											}
											t471 = regs2(t474);
										} else {
											t471 = i08a8dcbf66ebc119(l, lid0, t466, x74);
										}
										let t477 = splat(6u32);
										let t478 = clt_r(t471, t477);
										let t479 = t466 & t478;
										let mut t480: R<2> = t478;
										if any(&t479) {
											let t481: R<2>;
											let t482 = bits(&t479);
											if t482.count_ones() <= 2 {
												let t483 = words2(x74);
												let mut t484 = [0u32; 8];
												let mut t485 = t482;
												while t485 != 0 {
													let j = t485.trailing_zeros() as usize;
													t485 &= t485 - 1;
													let t486 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t483[j]);
													t484[j] = t486;
												}
												t481 = regs2(t484);
											} else {
												t481 = i573ef13bf854d876(l, lid0, t479, x74);
											}
											let t487: R<2>;
											let t488 = bits(&t479);
											if t488.count_ones() <= 2 {
												let t489 = words2(x74);
												let mut t490 = [0u32; 8];
												let mut t491 = t488;
												while t491 != 0 {
													let j = t491.trailing_zeros() as usize;
													t491 &= t491 - 1;
													let t492 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t489[j]);
													t490[j] = t492;
												}
												t487 = regs2(t490);
											} else {
												t487 = i08a8dcbf66ebc119(l, lid0, t479, x74);
											}
											let t493: R<2>;
											let t494 = bits(&t479);
											if t494.count_ones() <= 2 {
												let t495 = words2(t487);
												let mut t496 = [0u32; 8];
												let mut t497 = t494;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = icf4397005e52595b(l, lid0, splat(u32::MAX), t495[j]);
													t496[j] = t498;
												}
												t493 = regs2(t496);
											} else {
												t493 = i85d1fdb37ae7eb81(l, lid0, t479, t487);
											}
											let t499 = ceq_r(t481, t493);
											t480 = bsl_r(t479, t499, t480);
										}
										let t500 = t466 & t480;
										{
											x70 = bsl_r(t500, x74, x70);
										}
									}
								}
							}
							let t501 = cne_r(x70, t1);
							let t502 = t437 & t501;
							{
								let t503: R<2>;
								let t504 = bits(&t502);
								if t504.count_ones() <= 2 {
									let t505 = words2(x70);
									let mut t506 = [0u32; 8];
									let mut t507 = t504;
									while t507 != 0 {
										let j = t507.trailing_zeros() as usize;
										t507 &= t507 - 1;
										let t508 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t505[j]);
										t506[j] = t508;
									}
									t503 = regs2(t506);
								} else {
									t503 = ia483ae27748a776f(l, lid0, t502, x70);
								}
								x68 = bsl_r(t502, t503, x68);
							}
							let t509 = t437 & !t501;
							{
								let t510 = splat(6u32);
								let t511 = ceq_r(x60, t510);
								let t512 = x11 & t511;
								let t513 = !t512;
								let t514 = t513 | x52;
								let t515 = t509 & t514;
								{
									x67 = bsl_r(t515, x25, x67);
									x68 = bsl_r(t515, x25, x68);
									let t516 = x25;
									x25 = x25 - t515;
								}
							}
						}
						let t517 = t48 * x24;
						let t518 = x4 + t517;
						let t519 = words2(t518);
						stj_u32(t433, x61, |j| (x1 as *mut u8).add(t519[j] as usize * 1));
						let t520: R<2> = lo(x50);
						let t521 = x24 + t8;
						let t522 = t48 * t521;
						let t523 = x4 + t522;
						let t524 = words2(t523);
						stj_u32(t433, t520, |j| (x1 as *mut u8).add(t524[j] as usize * 1));
						let t525 = x24 + t9;
						let t526 = t48 * t525;
						let t527 = x4 + t526;
						let t528 = words2(t527);
						stj_u32(t433, x51, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						let t529: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t530 = x62 | t529;
						let t531: R<2> = R(core::array::from_fn(|r| vshlq_u32(x63[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t532 = t530 | t531;
						let t533 = splat(3u32);
						let t534 = x24 + t533;
						let t535 = t48 * t534;
						let t536 = x4 + t535;
						let t537 = words2(t536);
						stj_u32(t433, t532, |j| (x1 as *mut u8).add(t537[j] as usize * 1));
						let t538: R<2> = lo(x47);
						let t539 = x24 + t48;
						let t540 = t48 * t539;
						let t541 = x4 + t540;
						let t542 = words2(t541);
						stj_u32(t433, t538, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
						let t543: R<2> = lo(x48);
						let t544 = x24 + t295;
						let t545 = t48 * t544;
						let t546 = x4 + t545;
						let t547 = words2(t546);
						stj_u32(t433, t543, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						let t548 = splat(6u32);
						let t549 = x24 + t548;
						let t550 = t48 * t549;
						let t551 = x4 + t550;
						let t552 = words2(t551);
						stj_u32(t433, x67, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
						x75 = t7;
						x76 = 0u32;
						let mut t553 = t433;
						loop {
							let t554 = splat(x76);
							let t555 = clt_r(t554, x51);
							t553 = t553 & t555;
							if !any(&t553) { break; }
							let t556 = splat(x76);
							x77 = i56ad833411b3f4b2(l, lid0, t553, x0, x8, x9, x47, x48, t556);
							let t557 = cat_w(lo(x77), Z2);
							x79 = iff197201f43448af(l, lid0, t553, x0, x8, t557, &mut x78);
							x80 = t7;
							let t558 = x24 + t52;
							let t559 = splat(4u32.wrapping_mul(x76));
							x81 = t558 + t559;
							let t560 = t48 * x81;
							let t561 = x4 + t560;
							let t562 = words2(t561);
							stj_u32(t553, t7, |j| (x1 as *mut u8).add(t562[j] as usize * 1));
							let t563 = ceq_r(x79, t8);
							let t564 = t553 & t563;
							if any(&t564) {
								let t565: R<2>;
								let t566 = bits(&t564);
								if t566.count_ones() <= 2 {
									let t567 = words2(x4);
									let t568 = words2(x81);
									let t569 = words4(x78);
									let mut t570 = [0u32; 8];
									let mut t571 = t566;
									while t571 != 0 {
										let j = t571.trailing_zeros() as usize;
										t571 &= t571 - 1;
										let t572 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t567[j], t568[j], ((t569[8 + j] as u64) << 32 | t569[j] as u64) as i64);
										t570[j] = t572;
									}
									t565 = regs2(t570);
								} else {
									t565 = i54bcb1da4862f156(l, lid0, t564, x1, x4, x81, x78);
								}
								x82 = t565;
								let t573 = cne_r(x82, t1);
								let t574 = cge_r(x82, x24);
								let t575 = t573 & t574;
								let t576 = t564 & t575;
								if any(&t576) {
									x79 = bsl_r(t576, t533, x79);
									let t577 = x82 + t8;
									let t578 = t48 * t577;
									let t579 = x4 + t578;
									let t580 = ix_on(t576, t579);
									let t581 = ld_u32(x1 as *const u8, t580, 1);
									x80 = bsl_r(t576, t581, x80);
								}
								let t582 = t564 & !t575;
								if any(&t582) {
									let t583 = cne_r(x82, t1);
									let t584 = t582 & t583;
									if any(&t584) {
										x79 = bsl_r(t584, t9, x79);
										let t585 = x82 + t8;
										let t586 = t48 * t585;
										let t587 = x4 + t586;
										let t588 = ix_on(t584, t587);
										let t589 = ld_u32(x1 as *const u8, t588, 1);
										x80 = bsl_r(t584, t589, x80);
									}
									let t590 = t582 & !t583;
									{
										let t591 = cne_r(x60, t1);
										let t592 = x11 & t591;
										let t593 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
										let t594 = t592 & t593;
										let t595 = t590 & t594;
										{
											let t596: R<2>;
											let t597 = bits(&t595);
											if t597.count_ones() <= 2 {
												let mut t598 = [0u32; 8];
												let mut t599 = t597;
												while t599 != 0 {
													let j = t599.trailing_zeros() as usize;
													t599 &= t599 - 1;
													let t600 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t598[j] = t600;
												}
												t596 = regs2(t598);
											} else {
												let t601 = i1810c14a5cd977f1(l, lid0, t595, 255u32, 255u32, 0u32);
												t596 = splat(t601);
											}
											x80 = bsl_r(t595, t596, x80);
										}
										let t602 = t590 & !t594;
										{
											let t603 = ceq_r(x60, t1);
											let mut t604 = Z2;
											let t605 = t602 & t603;
											let t606 = t602 & !t603;
											{
												let t607 = splat(254u32);
												t604 = bsl_r(t605, t607, t604);
											}
											{
												t604 = bsl_r(t606, x60, t604);
											}
											let t608: R<2>;
											let t609 = bits(&t602);
											if t609.count_ones() <= 2 {
												let t610 = words2(x68);
												let t611 = words2(t604);
												let mut t612 = [0u32; 8];
												let mut t613 = t609;
												while t613 != 0 {
													let j = t613.trailing_zeros() as usize;
													t613 &= t613 - 1;
													let t614 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t610[j], t611[j], x76);
													t612[j] = t614;
												}
												t608 = regs2(t612);
											} else {
												t608 = ice59b9c68fba87dd(l, lid0, t602, x68, t604, x76);
											}
											x80 = bsl_r(t602, t608, x80);
										}
									}
								}
							}
							let t615 = ceq_r(x79, t9);
							let t616 = ceq_r(x79, t48);
							let t617 = t615 | t616;
							let t618 = ceq_r(x79, t295);
							let t619 = t617 | t618;
							let t620 = t553 & t619;
							{
								let t621 = splat(1u32.wrapping_shl(x76 as u32));
								let t622 = x75 | t621;
								x75 = bsl_r(t620, t622, x75);
							}
							let t623 = t48 * x81;
							let t624 = x4 + t623;
							let t625 = words2(t624);
							stj_u32(t553, x79, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = x81 + t8;
							let t627 = t48 * t626;
							let t628 = x4 + t627;
							let t629 = words2(t628);
							stj_u32(t553, x80, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
							let t630: R<2> = lo(x78);
							let t631 = x81 + t9;
							let t632 = t48 * t631;
							let t633 = x4 + t632;
							let t634 = words2(t633);
							stj_u32(t553, t630, |j| (x1 as *mut u8).add(t634[j] as usize * 1));
							let t635 = shr64(x78, 32u64 as u32);
							let t636: R<2> = lo(t635);
							let t637 = x81 + t533;
							let t638 = t48 * t637;
							let t639 = x4 + t638;
							let t640 = words2(t639);
							stj_u32(t553, t636, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
							let t641 = t553 & live;
							let t642 = x76;
							x76 = x76.wrapping_add(1u32);
						}
						let t643 = splat(7u32);
						let t644 = x24 + t643;
						let t645 = t48 * t644;
						let t646 = x4 + t645;
						let t647 = words2(t646);
						stj_u32(t433, x75, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
						let t648 = t48 * x51;
						let t649 = t52 + t648;
						let t650 = x24 + t649;
						x24 = bsl_r(t433, t650, x24);
						let t651 = ne64(x49, x12);
						let t652 = t433 & t651;
						{
							let t653 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x26 = bsl_r(t652, t653, x26);
						}
					}
				}
				let t654 = t208 & live;
				let t655 = x36;
				x36 = x36.wrapping_add(1u32);
				t208 = t208 & live;
			}
			if any(&live) {
				let t656 = live & x22;
				if any(&t656) {
					let t657 = t48 * x24;
					let t658 = x4 + t657;
					let t659 = words2(t658);
					stj_u32(t656, t52, |j| (x1 as *mut u8).add(t659[j] as usize * 1));
					let t660: R<2> = lo(x10);
					let t661 = x24 + t8;
					let t662 = t48 * t661;
					let t663 = x4 + t662;
					let t664 = words2(t663);
					stj_u32(t656, t660, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665 = x24 + t9;
					let t666 = t48 * t665;
					let t667 = x4 + t666;
					let t668 = words2(t667);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t668[j] as usize * 1));
					let t669 = splat(3u32);
					let t670 = x24 + t669;
					let t671 = t48 * t670;
					let t672 = x4 + t671;
					let t673 = splat(255u32);
					let t674 = words2(t672);
					stj_u32(t656, t673, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
					let t675 = x24 + t48;
					let t676 = t48 * t675;
					let t677 = x4 + t676;
					let t678 = words2(t677);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t678[j] as usize * 1));
					let t679 = splat(5u32);
					let t680 = x24 + t679;
					let t681 = t48 * t680;
					let t682 = x4 + t681;
					let t683 = words2(t682);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(6u32);
					let t685 = x24 + t684;
					let t686 = t48 * t685;
					let t687 = x4 + t686;
					let t688 = words2(t687);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = splat(7u32);
					let t690 = x24 + t689;
					let t691 = t48 * t690;
					let t692 = x4 + t691;
					let t693 = words2(t692);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					let t694 = x4 + t78;
					let t695 = words2(t694);
					stj_u32(t656, x25, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					res = bsl_r(t656, t7, res);
					live = live & !t656;
				}
				if any(&live) {
					let t696 = t48 * x24;
					let t697 = x4 + t696;
					let t698 = splat(6u32);
					let t699 = words2(t697);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t699[j] as usize * 1));
					let t700: R<2> = lo(x10);
					let t701 = x24 + t8;
					let t702 = t48 * t701;
					let t703 = x4 + t702;
					let t704 = words2(t703);
					stj_u32(live, t700, |j| (x1 as *mut u8).add(t704[j] as usize * 1));
					let t705 = x24 + t9;
					let t706 = t48 * t705;
					let t707 = x4 + t706;
					let t708 = words2(t707);
					stj_u32(live, x23, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
					let t709 = splat(3u32);
					let t710 = x24 + t709;
					let t711 = t48 * t710;
					let t712 = x4 + t711;
					let t713 = splat(255u32);
					let t714 = words2(t712);
					stj_u32(live, t713, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
					let t715 = x24 + t48;
					let t716 = t48 * t715;
					let t717 = x4 + t716;
					let t718 = words2(t717);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
					let t719 = splat(5u32);
					let t720 = x24 + t719;
					let t721 = t48 * t720;
					let t722 = x4 + t721;
					let t723 = words2(t722);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t723[j] as usize * 1));
					let t724 = x24 + t698;
					let t725 = t48 * t724;
					let t726 = x4 + t725;
					let t727 = words2(t726);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
					x83 = t7;
					x84 = 0u32;
					let mut t728 = live;
					loop {
						let t729 = splat(x84);
						let t730 = clt_r(t729, x23);
						t728 = t728 & t730;
						if !any(&t728) { break; }
						let t731 = splat64(((-1i32) as i64) as u64);
						let t732 = splat64(((-1i32) as i64) as u64);
						let t733 = splat(x84);
						x85 = i56ad833411b3f4b2(l, lid0, t728, x0, x8, x9, t731, t732, t733);
						let t734 = ceq_r(x85, t1);
						let t735 = t728 & t734;
						{
							res = bsl_r(t735, t52, res);
							live = live & !t735;
						}
						let t736 = t728 & live;
						if any(&t736) {
							let t737 = cat_w(lo(x85), Z2);
							x87 = iff197201f43448af(l, lid0, t736, x0, x8, t737, &mut x86);
							x88 = t7;
							let t738 = x24 + t52;
							let t739 = splat(4u32.wrapping_mul(x84));
							x89 = t738 + t739;
							let t740 = ceq_r(x87, t8);
							let t741 = t736 & t740;
							if any(&t741) {
								let t742: R<2>;
								let t743 = bits(&t741);
								if t743.count_ones() <= 2 {
									let t744 = words2(x4);
									let t745 = words2(x24);
									let t746 = words4(x86);
									let mut t747 = [0u32; 8];
									let mut t748 = t743;
									while t748 != 0 {
										let j = t748.trailing_zeros() as usize;
										t748 &= t748 - 1;
										let t749 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t744[j], t745[j], ((t746[8 + j] as u64) << 32 | t746[j] as u64) as i64);
										t747[j] = t749;
									}
									t742 = regs2(t747);
								} else {
									t742 = i54bcb1da4862f156(l, lid0, t741, x1, x4, x24, x86);
								}
								x90 = t742;
								let t750 = ceq_r(x90, t1);
								let t751 = t741 & t750;
								{
									res = bsl_r(t751, t698, res);
									live = live & !t751;
								}
								let t752 = t741 & live;
								if any(&t752) {
									x87 = bsl_r(t752, t9, x87);
									let t753 = x90 + t8;
									let t754 = t48 * t753;
									let t755 = x4 + t754;
									let t756 = ix_on(t752, t755);
									let t757 = ld_u32(x1 as *const u8, t756, 1);
									x88 = bsl_r(t752, t757, x88);
								}
							}
							let t758 = t736 & !t740;
							if any(&t758) {
								let t759 = ceq_r(x87, t698);
								let t760 = t758 & t759;
								{
									res = bsl_r(t760, t698, res);
									live = live & !t760;
								}
								let t761 = t758 & !t759;
								if any(&t761) {
									let t762 = ceq_r(x87, t7);
									let t763 = t761 & t762;
									{
										res = bsl_r(t763, t52, res);
										live = live & !t763;
									}
								}
							}
							let t764 = t736 & live;
							if any(&t764) {
								let t765 = splat(1u32.wrapping_shl(x84 as u32));
								let t766 = x83 | t765;
								x83 = bsl_r(t764, t766, x83);
								let t767 = t48 * x89;
								let t768 = x4 + t767;
								let t769 = words2(t768);
								stj_u32(t764, x87, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
								let t770 = x89 + t8;
								let t771 = t48 * t770;
								let t772 = x4 + t771;
								let t773 = words2(t772);
								stj_u32(t764, x88, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
								let t774: R<2> = lo(x86);
								let t775 = x89 + t9;
								let t776 = t48 * t775;
								let t777 = x4 + t776;
								let t778 = words2(t777);
								stj_u32(t764, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
								let t779 = shr64(x86, 32u64 as u32);
								let t780: R<2> = lo(t779);
								let t781 = x89 + t709;
								let t782 = t48 * t781;
								let t783 = x4 + t782;
								let t784 = words2(t783);
								stj_u32(t764, t780, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							}
						}
						let t785 = t728 & live;
						let t786 = x84;
						x84 = x84.wrapping_add(1u32);
						t728 = t728 & live;
					}
					if any(&live) {
						let t787 = splat(7u32);
						let t788 = x24 + t787;
						let t789 = t48 * t788;
						let t790 = x4 + t789;
						let t791 = words2(t790);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						let t792 = x4 + t78;
						let t793 = words2(t792);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wv_head_key`.
pub(super) unsafe fn i8c4ae7251bf3397c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9b: *const u8, x9i: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = icbe997ebadc373c4(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3 = clt_r(t2, x10);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = i2533686b320c5e7a(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words2(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7 = t1 & live;
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i8c4b0bf47ab15e17(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn i8c6329187d1b822f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = ib2eedb7de6deb8a6(l, lid0, live, t1, x1);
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
			t10 = ib2eedb7de6deb8a6(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `wave_gate_pick_items_n`.
pub(super) unsafe fn i8cc4a3385e38cb12(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = (x2 as *const u32).read_unaligned();
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	x8 = t0;
	let mut t1: bool = x7 == 3u32;
	if !t1 {
		let mut t2: bool = x7 == 4u32;
		if t2 {
			t2 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() != 0u32;
		}
		t1 = t2;
	}
	x9 = t1;
	let mut t3: bool = x8;
	if t3 {
		t3 = x9;
	}
	let t4: u32;
	if t3 {
		t4 = id97af64fc56f8a79(l, lid0, live, x6);
	} else {
		t4 = 0u32;
	}
	res = t4;
	return res;
}

/// `wv_settled`.
pub(super) unsafe fn i8cede7595aeba7d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i4e5e03d51a50f3d7(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `ow_hash`.
pub(super) unsafe fn i8cf93e21ccf202ec(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 312);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i0ba7b4dab29edcfb(l, lid0, t0, x0b, x0i, x1, t7);
		let t9: R<4>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = words4(t5);
			let t12 = words4(x4);
			let t13 = words4(t8);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = icc0936314fd6ce59(l, lid0, t0, t5, 0u32, x4, t8);
		}
		x4 = bsl_w(t0, t9, x4);
		let t18 = t0 & live;
		let t19 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `probe_below`.
#[inline]
pub(super) unsafe fn i8d201100c02dbc78(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(184u64);
	sta_u32(t0, live, x1);
	let t1 = x0 + splat64(192u64);
	sta_u64(t1, live, x2);
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i8d2c973021e3bdc6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1b7e3059078c7ced(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1b7e3059078c7ced(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_rows`.
pub(super) unsafe fn i8d6c53234519eecb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> [[u8; 8]; 8] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 8];
		let t4 = words2(x2_0);
		let t5 = words2(x2_4);
		for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	if any(&t8) {
		x2_4 = bsl_r(t8, x2_0, x2_4);
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = words2(t8);
		for j in 0..8 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t8;
	}
	if any(&live) {
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x3);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
				t16[8 + j] = vgetq_lane_u32::<0>(t18[2]);
			}
			t13 = regs4(t16);
		} else {
			let t19 = splat64(a4 as usize as u64);
			let t20 = splat(4u32);
			t13 = iafb2cfadabd7f763(l, lid0, live, t19, x3, t20);
		}
		let t21: R<2> = lo(t13);
		x2_0 = t1 + t21;
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words2(x3);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t24[j], 2u32);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
				t25[8 + j] = vgetq_lane_u32::<0>(t27[2]);
			}
			t22 = regs4(t25);
		} else {
			let t28 = splat64(a4 as usize as u64);
			let t29 = splat(2u32);
			t22 = iafb2cfadabd7f763(l, lid0, live, t28, x3, t29);
		}
		let t30: R<2> = lo(t22);
		x2_4 = x2_0 + t30;
		let mut t31 = [[0u8; 8]; 8];
		let t32 = words2(x2_0);
		let t33 = words2(x2_4);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t32[j]); (t31[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t33[j]); }
		let t34 = words2(live);
		for j in 0..8 { if t34[j] != 0 { res[j] = (((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i8d6ce934d88d7a2e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i260430ce61f49ef4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i260430ce61f49ef4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `reach`.
pub(super) unsafe fn i8e0c80718530827d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = i59d2daca6a742d06(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `wave_head_settle_items_n`.
#[inline]
pub(super) unsafe fn i8e130cc70f0c6372(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i8e2182a05471c889(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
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
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

